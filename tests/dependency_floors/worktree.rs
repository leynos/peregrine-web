//! Worktree-copy cases for `scripts/check-dependency-floors.sh`.
//!
//! The script archives the worktree into a scratch tree before resolving, so
//! the copy must skip tracked paths deleted without staging and keep symlinks.

use super::{
    collect,
    support::{DirectDependency, FloorsFixture, Resolution, RunOptions},
};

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
