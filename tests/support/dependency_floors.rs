//! Fixture repository and stub Cargo for the dependency-floor script tests.
//!
//! The fixture copies the real `scripts/check-dependency-floors.sh` into a
//! private repository with stub `cargo` and `git` executables. The stubs let a
//! test choose the resolved metadata without touching the network or a real
//! build, and record every Cargo invocation so the test can assert which stages
//! ran.

use std::{
    error::Error,
    io,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{
    ambient_authority,
    fs::{Permissions, PermissionsExt},
    fs_utf8::Dir,
};
use serde_json::{Value, json};

type Read<T> = Result<T, Box<dyn Error>>;
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Stub Cargo answering each subcommand from the fixture metadata and trace.
///
/// `net.offline` models Cargo's configuration discovery: the root setting is
/// inherited everywhere, the tree setting is a deeper configuration that wins
/// when queried from `target/dependency-floors/tree`, and `CARGO_NET_OFFLINE`
/// overrides both. The trace records the working directory each call used.
const FAKE_CARGO: &str = concat!(
    "#!/bin/sh\n",
    "printf 'cargo:%s@%s\\n' \"$*\" \"$PWD\" >> \"$FLOORS_TRACE\"\n",
    "case \"$1\" in\n",
    "  -Zunstable-options)\n",
    "    case \" $* \" in\n",
    "      *' net.offline '*)\n",
    "        if [ -n \"${CARGO_NET_OFFLINE:-}\" ]; then\n",
    "          offline=$CARGO_NET_OFFLINE\n",
    "        else\n",
    "          case \"$PWD\" in\n",
    "            */target/dependency-floors/tree)\n",
    "              offline=${FLOORS_TREE_NET_OFFLINE:-${FLOORS_ROOT_NET_OFFLINE:-unset}} ;;\n",
    "            *) offline=${FLOORS_ROOT_NET_OFFLINE:-unset} ;;\n",
    "          esac\n",
    "        fi\n",
    "        case \"$offline\" in\n",
    "          unset) printf 'error: config value `net.offline` is not set\\n' >&2; exit 101 ;;\n",
    "          error) printf 'error: configuration is unreadable\\n' >&2; exit 101 ;;\n",
    "          *) printf '%s\\n' \"$offline\" ;;\n",
    "        esac ;;\n",
    "      *) printf '%s\\n' '[\"-Zthreads=8\"]' ;;\n",
    "    esac ;;\n",
    "  generate-lockfile) exit 0 ;;\n",
    "  metadata) cat \"$FLOORS_METADATA\" ;;\n",
    "  tree) printf 'fixture v0.1.0\\n' ;;\n",
    "  check) exit 0 ;;\n",
    "  *) exit 1 ;;\n",
    "esac\n",
);

/// Stub Git modelling `ls-files -c`, `-o`, and `--exclude-standard`: tracked
/// paths are `Cargo.toml` and `FLOORS_EXTRA_TRACKED`, untracked paths are
/// `FLOORS_UNTRACKED`, and `FLOORS_IGNORED` is listed only without
/// `--exclude-standard`.
const FAKE_GIT: &str = concat!(
    "#!/bin/sh\n",
    "case \"$1\" in\n",
    "  ls-files)\n",
    "    flags=''; exclude=0\n",
    "    for arg in \"$@\"; do case \"$arg\" in\n",
    "      --exclude-standard) exclude=1 ;;\n",
    "      -*) flags=\"$flags${arg#-}\" ;;\n",
    "    esac; done\n",
    "    case \"$flags\" in *c*) printf 'Cargo.toml\\0'\n",
    "      for p in ${FLOORS_EXTRA_TRACKED:-}; do printf '%s\\0' \"$p\"; done ;;\n",
    "    esac\n",
    "    case \"$flags\" in *o*)\n",
    "      for p in ${FLOORS_UNTRACKED:-}; do printf '%s\\0' \"$p\"; done\n",
    "      if [ \"$exclude\" = 0 ]; then\n",
    "        for p in ${FLOORS_IGNORED:-}; do printf '%s\\0' \"$p\"; done\n",
    "      fi ;;\n",
    "    esac ;;\n",
    "  *) exit 1 ;;\n",
    "esac\n",
);

/// How one direct dependency resolves in the fixture metadata.
#[derive(Clone, Copy)]
pub(super) enum Resolution {
    /// Resolved to a registry package at this version.
    Resolved(&'static str),
    /// Absent from the resolved graph; only valid for an optional dependency.
    Absent,
}

/// Options for a floor-script run beyond the dependency metadata.
#[derive(Clone, Copy, Default)]
pub(super) struct RunOptions {
    /// The `net.offline` value the stub reports for configuration visible from
    /// the repository root; `None` reports it unset everywhere it is not
    /// overridden.
    pub(super) root_net_offline: Option<&'static str>,
    /// The `net.offline` value the stub reports for a deeper configuration
    /// under `target/dependency-floors/`, which wins when the query runs from
    /// the scratch tree; `None` inherits the root value.
    pub(super) tree_net_offline: Option<&'static str>,
    /// A `CARGO_NET_OFFLINE` value set for the child; the stub lets it
    /// override both configuration files, as Cargo does.
    pub(super) cargo_net_offline: Option<&'static str>,
    /// Extra tracked paths the stub Git lists, space separated.
    pub(super) extra_tracked: &'static str,
    /// Untracked paths the stub Git lists only when `-o` is requested.
    pub(super) untracked: &'static str,
    /// Ignored paths the stub Git lists only for `-o` without
    /// `--exclude-standard`.
    pub(super) ignored: &'static str,
}

/// Which dependency table a fixture dependency is declared in.
#[derive(Clone, Copy, Default)]
pub(super) enum DependencyKind {
    /// A `[dependencies]` entry, which Cargo metadata reports with a null kind.
    #[default]
    Normal,
    /// A `[dev-dependencies]` entry, which Cargo metadata reports as `"dev"`.
    Dev,
}

impl DependencyKind {
    /// Returns the `kind` value Cargo metadata reports for this table.
    fn metadata_kind(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Dev => Some("dev"),
        }
    }
}

/// One direct dependency the fixture manifest declares.
#[derive(Clone, Copy)]
pub(super) struct DirectDependency {
    /// Crate name as written in the manifest.
    name: &'static str,
    /// Requirement string the fixture metadata reports.
    requirement: &'static str,
    /// Which dependency table declares it.
    kind: DependencyKind,
    /// Whether the dependency is optional.
    optional: bool,
    /// Resolution chosen by the stub metadata.
    resolution: Resolution,
}

impl DirectDependency {
    /// Builds a normal dependency with a resolution.
    pub(super) const fn new(
        name: &'static str,
        requirement: &'static str,
        resolution: Resolution,
    ) -> Self {
        Self {
            name,
            requirement,
            kind: DependencyKind::Normal,
            optional: false,
            resolution,
        }
    }

    /// Builds an optional dependency with a resolution.
    pub(super) const fn optional(
        name: &'static str,
        requirement: &'static str,
        resolution: Resolution,
    ) -> Self {
        let mut dependency = Self::new(name, requirement, resolution);
        dependency.optional = true;
        dependency
    }

    /// Builds a development dependency with a resolution.
    pub(super) const fn dev(
        name: &'static str,
        requirement: &'static str,
        resolution: Resolution,
    ) -> Self {
        let mut dependency = Self::new(name, requirement, resolution);
        dependency.kind = DependencyKind::Dev;
        dependency
    }

    /// Returns the resolved package id and version, when resolved.
    fn package(self) -> Option<(String, &'static str)> {
        match self.resolution {
            Resolution::Resolved(version) => {
                Some((format!("registry#{}@{version}", self.name), version))
            }
            Resolution::Absent => None,
        }
    }
}

/// Renders fixture Cargo metadata for the given direct dependencies.
fn metadata(dependencies: &[DirectDependency]) -> Value {
    let root_entries: Vec<Value> = dependencies
        .iter()
        .map(|dep| {
            json!({
                "name": dep.name,
                "req": dep.requirement,
                "kind": dep.kind.metadata_kind(),
                "optional": dep.optional,
            })
        })
        .collect();
    let mut packages = vec![json!({
        "id": "root",
        "name": "fixture",
        "version": "0.1.0",
        "dependencies": root_entries,
    })];
    let mut node_deps = Vec::new();
    for dep in dependencies {
        let Some((package_id, version)) = dep.package() else {
            continue;
        };
        packages.push(json!({
            "id": package_id,
            "name": dep.name,
            "version": version,
        }));
        node_deps.push(json!({
            "name": dep.name.replace('-', "_"),
            "pkg": package_id,
            "dep_kinds": [{"kind": dep.kind.metadata_kind(), "target": null}],
        }));
    }
    json!({
        "packages": packages,
        "workspace_members": ["root"],
        "resolve": {"nodes": [{"id": "root", "deps": node_deps}]},
    })
}

/// Owns a private fixture repository, stubs, and metadata file.
pub(super) struct FloorsFixture {
    /// Parent scratch directory removed on drop.
    parent: Dir,
    /// Name of the scratch directory under the parent.
    name: String,
    /// Absolute path of the scratch directory.
    scratch_path: Utf8PathBuf,
    /// Absolute path of the fixture repository root.
    repo_path: Utf8PathBuf,
    /// Directory holding the stub executables.
    bin_path: Utf8PathBuf,
    /// File holding the fixture Cargo metadata JSON.
    metadata_path: Utf8PathBuf,
    /// File recording every stub Cargo invocation.
    trace_path: Utf8PathBuf,
}

impl FloorsFixture {
    /// Creates the fixture repository and its stub executables.
    pub(super) fn new() -> Read<Self> {
        let parent_path = Utf8PathBuf::from_path_buf(std::env::temp_dir())
            .map_err(|path| io::Error::other(format!("non-UTF-8 temp path: {}", path.display())))?;
        let parent = Dir::open_ambient_dir(&parent_path, ambient_authority())?;
        let name = format!(
            "peregrine-dependency-floors-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        );
        parent.create_dir(&name)?;
        let scratch = parent.open_dir(&name)?;
        scratch.create_dir("repo")?;
        scratch.create_dir("repo/scripts")?;
        scratch.create_dir("bin")?;
        let repo = scratch.open_dir("repo")?;
        repo.write("Cargo.toml", "[package]\nname = \"fixture\"\n")?;
        let root = Dir::open_ambient_dir(
            Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
            ambient_authority(),
        )?;
        let script = root.read_to_string("scripts/check-dependency-floors.sh")?;
        repo.write("scripts/check-dependency-floors.sh", script)?;

        let bin = scratch.open_dir("bin")?;
        bin.write("cargo", FAKE_CARGO)?;
        bin.write("git", FAKE_GIT)?;
        for executable in ["cargo", "git"] {
            bin.set_permissions(executable, Permissions::from_mode(0o700))?;
        }

        let scratch_path = parent_path.join(&name);
        Ok(Self {
            parent,
            name,
            repo_path: scratch_path.join("repo"),
            bin_path: scratch_path.join("bin"),
            metadata_path: scratch_path.join("metadata.json"),
            trace_path: scratch_path.join("trace"),
            scratch_path,
        })
    }

    /// Writes metadata for these dependencies and runs the floor script.
    pub(super) fn run(&self, dependencies: &[DirectDependency]) -> Read<Output> {
        self.run_with(dependencies, RunOptions::default())
    }

    /// Writes metadata and run options for these dependencies and runs the
    /// floor script.
    ///
    /// The child gets a cleared environment with only the variables the
    /// script and stubs need, so an inherited `BASH_ENV` or Git configuration
    /// cannot put another `git` ahead of the stub.
    pub(super) fn run_with(
        &self,
        dependencies: &[DirectDependency],
        options: RunOptions,
    ) -> Read<Output> {
        let source = serde_json::to_string(&metadata(dependencies))?;
        let scratch = self.parent.open_dir(&self.name)?;
        scratch.write("metadata.json", source)?;
        scratch.write("trace", "")?;
        let mut command = Command::new("bash");
        command
            .env_clear()
            .arg(self.repo_path.join("scripts/check-dependency-floors.sh"))
            .env("CARGO", self.bin_path.join("cargo"))
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin_path))
            .env("HOME", &self.scratch_path)
            .env("FLOORS_METADATA", self.metadata_path.as_str())
            .env("FLOORS_TRACE", self.trace_path.as_str())
            .env("FLOORS_EXTRA_TRACKED", options.extra_tracked)
            .env("FLOORS_UNTRACKED", options.untracked)
            .env("FLOORS_IGNORED", options.ignored);
        for (name, value) in [
            ("FLOORS_ROOT_NET_OFFLINE", options.root_net_offline),
            ("FLOORS_TREE_NET_OFFLINE", options.tree_net_offline),
            ("CARGO_NET_OFFLINE", options.cargo_net_offline),
        ] {
            if let Some(offline) = value {
                command.env(name, offline);
            }
        }
        Ok(command.output()?)
    }

    /// Writes a file into the fixture repository.
    pub(super) fn write_file(&self, path: &str, contents: &str) -> Read<()> {
        let scratch = self.parent.open_dir(&self.name)?;
        scratch.open_dir("repo")?.write(path, contents)?;
        Ok(())
    }

    /// Creates a directory in the fixture repository.
    pub(super) fn create_dir(&self, path: &str) -> Read<()> {
        let scratch = self.parent.open_dir(&self.name)?;
        scratch.open_dir("repo")?.create_dir_all(path)?;
        Ok(())
    }

    /// Creates a symbolic link in the fixture repository.
    #[cfg(unix)]
    pub(super) fn symlink(&self, target: &str, link: &str) -> Read<()> {
        let scratch = self.parent.open_dir(&self.name)?;
        scratch.open_dir("repo")?.symlink(target, link)?;
        Ok(())
    }

    /// Returns whether a path exists in the copied scratch tree.
    pub(super) fn tree_path_exists(&self, path: &str) -> Read<bool> {
        let scratch = self.parent.open_dir(&self.name)?;
        let tree = scratch.open_dir("repo/target/dependency-floors/tree")?;
        Ok(tree.try_exists(path)?)
    }

    /// Returns whether a path in the copied scratch tree is a symbolic link.
    #[cfg(unix)]
    pub(super) fn tree_path_is_symlink(&self, path: &str) -> Read<bool> {
        let scratch = self.parent.open_dir(&self.name)?;
        let tree = scratch.open_dir("repo/target/dependency-floors/tree")?;
        Ok(tree.symlink_metadata(path)?.is_symlink())
    }

    /// Returns the recorded stub Cargo invocations, one per line.
    pub(super) fn trace(&self) -> Read<String> {
        let scratch = self.parent.open_dir(&self.name)?;
        Ok(scratch.read_to_string("trace")?)
    }
}

impl Drop for FloorsFixture {
    fn drop(&mut self) { drop(self.parent.remove_dir_all(&self.name)); }
}
