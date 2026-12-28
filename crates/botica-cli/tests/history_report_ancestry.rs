//! `botica history report`: the pairing of a hook run and a CI run by the ancestry of their
//! commits in a real repository (ADR 0019 decision 8).

mod common;

use common::history::{
    ci_run, finding, hook_run, joined, joined_pair, section, write_downloaded, write_local,
};
use common::record::{git, repository};
use std::fs;

/// A repository on `topic` with two commits, and their names.
fn two_commits(name: &str) -> (std::path::PathBuf, String, String) {
    let dir = repository(name);
    let first = git(&dir, &["rev-parse", "HEAD"]);
    fs::write(dir.join("b.py"), "y = 1\n").expect("write b.py");
    git(&dir, &["add", "b.py"]);
    git(&dir, &["commit", "--quiet", "-m", "second"]);
    let second = git(&dir, &["rev-parse", "HEAD"]);
    (dir, first, second)
}

#[test]
fn a_hook_run_pairs_with_a_ci_run_when_its_commit_is_an_ancestor_of_the_head() {
    let (dir, first, second) = two_commits("history-ancestor");
    let text = joined_pair(
        &dir,
        hook_run(60).commit(&first),
        ci_run(2, 3600).head(&second),
    );

    assert!(
        section(&text, "Caught before the commit").contains("no-utils: 1"),
        "the order is the one of the commits, not the one of the clocks: {text}"
    );
}

#[test]
fn a_hook_run_on_the_head_itself_does_not_pair_even_when_its_clock_is_earlier() {
    let (dir, _, second) = two_commits("history-same-commit");
    let text = joined_pair(
        &dir,
        hook_run(7200).commit(&second),
        ci_run(2, 3600).head(&second),
    );

    assert!(
        section(&text, "Caught before the commit").contains("none has a CI run"),
        "{text}"
    );
}

#[test]
fn a_ci_run_on_an_older_head_pairs_with_no_hook_run_that_came_after_a_newer_one() {
    let (dir, first, second) = two_commits("history-rerun");
    write_local(
        &dir,
        &[hook_run(1000).commit("dddddddddddddddddddddddddddddddddddddddd")],
        &[finding(1, "no-utils", 1)],
    );
    let downloads = dir.join("downloads");
    write_downloaded(
        &downloads,
        "100",
        true,
        &[ci_run(2, 3000).head(&second)],
        &[],
    );
    write_downloaded(&downloads, "101", true, &[ci_run(3, 500).head(&first)], &[]);

    let text = joined(&dir);

    let caught = section(&text, "Caught before the commit");
    assert!(caught.contains("none has a CI run"), "{text}");
}
