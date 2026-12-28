#!/usr/bin/env bash
# Check that every direct dependency is honest about its caret floor.
#
# `-Zdirect-minimal-versions` resolves each direct dependency at the lowest
# version its requirement admits. A floor is honest only when that resolution
# really lands on the floor and the whole tree type-checks there. The real
# `Cargo.lock` is never rewritten: the working tree's tracked and
# untracked-but-not-ignored files (excluding `.cargo/`) are copied into a fresh
# scratch tree under `target/dependency-floors/`, where minimal versions are
# resolved, compared with the declared floors, and type-checked with `--locked`.

set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd -- "$script_dir/.." && pwd)
floors_root="$repo_root/target/dependency-floors"
tree_dir="$floors_root/tree"
build_dir="$floors_root/build"
metadata_file="$floors_root/metadata.json"
CARGO=${CARGO:-cargo}

fail() {
  printf 'dependency-floors: %s\n' "$*" >&2
  exit 1
}

note() {
  printf 'dependency-floors: %s\n' "$*" >&2
}

# Recreate the scratch tree from everything Git would commit or leave
# untracked (and not ignored), so an uncommitted floor raise can be checked
# before it lands. `.cargo/` is left out so Cargo discovers the worktree's own
# configuration by walking up from the scratch tree.
rm -rf -- "$tree_dir"
mkdir -p -- "$tree_dir"
(
  cd -- "$repo_root"
  git ls-files -co --exclude-standard -z |
    grep -zv '^\.cargo/' |
    while IFS= read -r -d '' path; do
      # A tracked file deleted or renamed in the worktree but not staged is
      # still listed by `git ls-files -c`; skip it so tar does not fail on a
      # path that no longer exists. Symlinks, including broken ones, stay.
      if [ -e "$path" ] || [ -L "$path" ]; then
        printf '%s\0' "$path"
      fi
    done |
    tar --null -T - -cf - |
    tar -xf - -C "$tree_dir"
)

# Minimal resolution needs the live registry index: it must see every release
# to choose the lowest one. Refuse rather than resolving against a stale cache
# and reporting a misleading floor. Query Cargo from the scratch tree rather
# than the repository root: Cargo gives configuration nearer the working
# directory precedence, so `target/dependency-floors/.cargo/config.toml` or
# `target/.cargo/config.toml` can enable `net.offline` even when the root
# reports it unset. `cargo config get` reports Cargo's effective `net.offline`,
# so an explicit `CARGO_NET_OFFLINE=false` is allowed and an inherited
# `net.offline = true` is refused.
offline_stderr="$floors_root/net-offline.err"
if effective_offline=$(
  cd -- "$tree_dir"
  "$CARGO" -Zunstable-options config get --format json-value net.offline 2>"$offline_stderr"
); then
  if [ "$effective_offline" = true ]; then
    fail 'Cargo net.offline is enabled; unset CARGO_NET_OFFLINE and net.offline so minimal versions resolve against the live index'
  fi
elif ! grep -q 'is not set' "$offline_stderr"; then
  cat -- "$offline_stderr" >&2
  fail 'cannot determine Cargo net.offline; Cargo could not report its configuration'
fi

# Print the effective rustflags so a surprising build configuration is visible
# in the log beside the floors result.
(
  cd -- "$tree_dir"
  "$CARGO" -Zunstable-options config get build.rustflags
)

note 'resolving direct dependencies at their declared floors'
# On a conflict Cargo names both the crate whose floor is unreachable and the
# package that requires a higher version, which is exactly the diagnostic a
# contributor needs.
(
  cd -- "$tree_dir"
  "$CARGO" generate-lockfile -Zdirect-minimal-versions
) || fail 'a direct caret floor is not reachable; the Cargo conflict above names the forcing package'

(
  cd -- "$tree_dir"
  "$CARGO" metadata --format-version 1 --locked >"$metadata_file"
)

# Compare every direct requirement in the copied manifest with the version the
# minimal resolution chose. A difference means the requirement is not a real
# floor: another package forced a higher version into the graph.
if ! python3 - "$metadata_file" "$tree_dir" "$CARGO" <<'PY'
import json
import re
import subprocess
import sys

metadata_path, tree_dir, cargo = sys.argv[1], sys.argv[2], sys.argv[3]
with open(metadata_path, encoding="utf-8") as handle:
    metadata = json.load(handle)

packages = {package["id"]: package for package in metadata["packages"]}
root = next(
    package
    for package in metadata["packages"]
    if package["id"] in metadata["workspace_members"]
)
node = next(node for node in metadata["resolve"]["nodes"] if node["id"] == root["id"])

# The resolve node names a dependency by its rename (`async_trait`); the
# manifest dependency is keyed by the real crate name (`async-trait`). Index
# resolved packages by (kind, crate name) instead.
resolved = {}
for dependency in node["deps"]:
    package = packages[dependency["pkg"]]
    for kind in dependency.get("dep_kinds") or [{"kind": None}]:
        resolved[(kind.get("kind"), package["name"])] = package

CORE = re.compile(r"^(?P<major>\d+)\.(?P<minor>\d+)\.(?P<patch>\d+)(?P<rest>[-+].*)?$")


def split_version(text):
    """Return ((major, minor, patch), has_pre_release) or raise ValueError."""
    match = CORE.match(text)
    if not match:
        raise ValueError(f"version {text!r} is not a full version")
    rest = match["rest"] or ""
    return (int(match["major"]), int(match["minor"]), int(match["patch"])), rest.startswith("-")


def floor_of(requirement):
    if not requirement.startswith("^"):
        raise ValueError(f"requirement {requirement!r} is not a caret requirement")
    floor, has_pre = split_version(requirement[1:])
    if has_pre:
        raise ValueError(f"requirement {requirement!r} carries a pre-release")
    return floor


def table_name(kind):
    """Return the manifest table name for a Cargo dependency kind."""
    return {"dev": "dev-dependencies", "build": "build-dependencies"}.get(kind, "dependencies")


matched = []
problems = []
for dependency in sorted(root["dependencies"], key=lambda item: (item["kind"] or "", item["name"])):
    kind = dependency.get("kind")
    name = dependency["name"]
    requirement = dependency["req"]
    try:
        floor = floor_of(requirement)
    except ValueError as error:
        problems.append((name, f"{name}: {error}"))
        continue
    package = resolved.get((kind, name))
    if package is None:
        # An optional dependency may be absent from the resolved graph.
        if dependency.get("optional"):
            continue
        problems.append((name, f"{name}: no resolved package for {requirement}"))
        continue
    actual, has_pre = split_version(package["version"])
    if has_pre:
        problems.append(
            (name, f"{name}: resolved {package['version']} is a pre-release, not a floor")
        )
        continue
    if actual != floor:
        floor_text = ".".join(str(part) for part in floor)
        problems.append(
            (name, f"{name}: requirement {requirement} resolves to {package['version']}, above its floor {floor_text}")
        )
        continue
    matched.append((table_name(kind), name, package["version"]))

if problems:
    for _, problem in problems:
        print(f"dependency-floors: {problem}", file=sys.stderr)
    for name, _ in problems:
        package = resolved.get((None, name)) or resolved.get(("dev", name)) or resolved.get(("build", name))
        if package is None:
            continue
        version = package["version"]
        print(f"dependency-floors: packages forcing {name} {version}:", file=sys.stderr)
        subprocess.run(
            [cargo, "tree", "-i", f"{name}@{version}", "--locked"],
            cwd=tree_dir,
            check=False,
        )
    sys.exit(1)

# Every direct dependency resolved at its floor; print the verified floors
# before the type check, which may fail if the floor's API is insufficient.
for table, name, version in matched:
    print(f"dependency-floors: {table} {name} {version}")
PY
then
  fail 'one or more direct dependencies did not resolve at their declared floor'
fi

note 'type-checking every target and feature at the floors'
(
  cd -- "$tree_dir"
  CARGO_TARGET_DIR="$build_dir" "$CARGO" check --all-targets --all-features --locked
)
note 'every direct dependency type-checks at its declared floor'
