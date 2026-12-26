//! Worktree-copy cases for `scripts/check-dependency-floors.sh`.
//!
//! The script archives the worktree into a scratch tree before resolving, so
//! the copy must skip tracked paths deleted without staging, keep symlinks,
//! leave `.cargo/` out so Cargo discovers the worktree's own configuration,
//! and include untracked files that Git would commit while omitting ignored
//! ones.

use super::{
    collect,
    support::{DirectDependency, FloorsFixture, Resolution, RunOptions},
};

/// Returns the one resolution the copy cases use.
fn floor_resolution() -> [DirectDependency; 1] {
    [DirectDependency::new(
        "bytes",
        "^1.12.1",
        Resolution::Resolved("1.12.1"),
    )]
}

/// `.cargo/` files are left out of the scratch tree while tracked files stay.
#[test]
fn cargo_directory_is_excluded_from_the_scratch_tree() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    fixture
        .write_file("kept.txt", "kept\n")
        .expect("write a tracked file");
    fixture
        .create_dir(".cargo")
        .expect("create the .cargo directory");
    fixture
        .write_file(".cargo/config.toml", "[net]\noffline = false\n")
        .expect("write a .cargo configuration");
    let output = fixture
        .run_with(
            &floor_resolution(),
            RunOptions {
                extra_tracked: ".cargo/config.toml kept.txt",
                ..RunOptions::default()
            },
        )
        .expect("run the dependency-floor script");
    let outcome = collect(&fixture, &output);
    assert!(
        outcome.succeeded,
        "the script must succeed with a .cargo directory: {}",
        outcome.stderr
    );
    assert!(
        !fixture
            .tree_path_exists(".cargo/config.toml")
            .expect("inspect the scratch tree"),
        ".cargo/ must be left out of the scratch tree so Cargo finds the worktree configuration"
    );
    assert!(
        fixture
            .tree_path_exists("kept.txt")
            .expect("inspect the scratch tree"),
        "tracked files beside .cargo/ must still be copied"
    );
}

/// Untracked non-ignored files are copied and ignored files are not.
#[test]
fn untracked_files_are_copied_and_ignored_files_are_not() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    fixture
        .write_file("untracked.txt", "untracked\n")
        .expect("write an untracked file");
    fixture
        .write_file("ignored.txt", "ignored\n")
        .expect("write an ignored file");
    let output = fixture
        .run_with(
            &floor_resolution(),
            RunOptions {
                untracked: "untracked.txt",
                ignored: "ignored.txt",
                ..RunOptions::default()
            },
        )
        .expect("run the dependency-floor script");
    let outcome = collect(&fixture, &output);
    assert!(
        outcome.succeeded,
        "the script must succeed with untracked files: {}",
        outcome.stderr
    );
    assert!(
        fixture
            .tree_path_exists("untracked.txt")
            .expect("inspect the scratch tree"),
        "untracked non-ignored files must be copied into the scratch tree"
    );
    assert!(
        !fixture
            .tree_path_exists("ignored.txt")
            .expect("inspect the scratch tree"),
        "ignored files must not be copied into the scratch tree"
    );
}

/// Scratch-tree inspection errors are reported rather than read as absence.
#[test]
fn scratch_tree_inspection_errors_are_propagated() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    fixture
        .create_dir("target/dependency-floors/tree")
        .expect("create the scratch tree directory");
    fixture
        .write_file("target/dependency-floors/tree/blocker", "not a directory\n")
        .expect("write a file in the scratch tree");
    let inspected = fixture.tree_path_exists("blocker/child");
    assert!(
        inspected.is_err(),
        "inspection errors must propagate instead of reading as absence: {inspected:?}"
    );
}

/// Tracked paths deleted from the worktree are skipped while symlinks are
/// copied into the scratch tree.
#[cfg(unix)]
#[test]
fn deleted_tracked_paths_are_skipped_and_symlinks_are_copied() {
    let fixture = FloorsFixture::new().expect("create a dependency-floor fixture");
    fixture
        .write_file("kept.txt", "kept\n")
        .expect("write a tracked file");
    fixture
        .symlink("kept.txt", "link.txt")
        .expect("create a tracked symlink");
    fixture
        .symlink("missing.txt", "broken-link.txt")
        .expect("create a broken tracked symlink");
    let output = fixture
        .run_with(
            &[DirectDependency::new(
                "bytes",
                "^1.12.1",
                Resolution::Resolved("1.12.1"),
            )],
            RunOptions {
                extra_tracked: "kept.txt link.txt broken-link.txt deleted.txt",
                ..RunOptions::default()
            },
        )
        .expect("run the dependency-floor script");
    let outcome = collect(&fixture, &output);
    assert!(
        outcome.succeeded,
        "a deleted tracked path must not fail the copy: {}",
        outcome.stderr
    );
    assert!(
        fixture
            .tree_path_exists("kept.txt")
            .expect("inspect the scratch tree"),
        "existing tracked files must be copied"
    );
    assert!(
        fixture
            .tree_path_is_symlink("link.txt")
            .expect("inspect the scratch tree"),
        "tracked symlinks must be copied as symlinks"
    );
    assert!(
        fixture
            .tree_path_is_symlink("broken-link.txt")
            .expect("inspect the scratch tree"),
        "broken tracked symlinks must be copied as symlinks"
    );
    assert!(
        !fixture
            .tree_path_exists("deleted.txt")
            .expect("inspect the scratch tree"),
        "absent tracked paths must not appear in the scratch tree"
    );
}
