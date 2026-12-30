//! `review-coverage-current` in `botica lint`: the run reads the roles of `[review]` and the files
//! their blocks cover from the working tree, and fails on a stale block.

mod common;

use std::path::PathBuf;

use common::{botica, project_in, stdout, write};

const SELECTED: &str = "select = [\"review-coverage-current\"]\npreview = true\n\n\
                        [review]\nroles = [\"tests\"]\n";
const CI: &str = "jobs:\n  test:\n    runs-on: ubuntu-latest\n";
const ROLE: &str =
    "---\nrole: tests\ncovered:\n  jobs:\n    - file: .github/workflows/ci.yml\n      \
                    id: test\n---\n\n";

fn block(ci: &str) -> String {
    format!(
        "<!-- botica:covered -->\n- job \"test\" in \".github/workflows/ci.yml\": blake3 {}\n\
         <!-- /botica:covered -->\n",
        blake3::hash(ci.as_bytes()).to_hex()
    )
}

#[test]
fn an_edit_of_a_covered_workflow_fails_the_run_until_the_block_is_refreshed() {
    let dir = project_in("review-coverage-current", "stale", Some(SELECTED));
    write(&dir, ".github/workflows/ci.yml", CI);
    write(
        &dir,
        ".github/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block(CI)),
    );
    let current = botica(&dir, &[]);
    assert!(current.status.success(), "{}", stdout(&current));

    let edited = CI.replace("ubuntu", "macos");
    write(&dir, ".github/workflows/ci.yml", &edited);
    let stale = botica(&dir, &[]);
    let text = stdout(&stale);
    assert!(!stale.status.success(), "{text}");
    assert!(
        text.contains(
            ".github/review/tests/REVIEW.md:9:1: error [review-coverage-current] This coverage \
             block is stale"
        ),
        "{text}"
    );
    assert!(
        text.contains(&blake3::hash(edited.as_bytes()).to_hex().to_string()),
        "{text}"
    );

    write(
        &dir,
        ".github/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block(&edited)),
    );
    assert!(botica(&dir, &[]).status.success());
}

#[cfg(unix)]
#[test]
fn review_dir_moves_the_roles_and_a_symbolic_link_is_refused() {
    let config = SELECTED.replace("[review]\n", "[review]\ndir = \"review\"\n");
    let dir = project_in("review-coverage-current", "dir", Some(&config));
    write(&dir, "shared/ci.yml", CI);
    write(
        &dir,
        "review/tests/REVIEW.md",
        &format!("{ROLE}{}", block(CI)),
    );
    std::fs::create_dir_all(dir.join(".github/workflows")).unwrap();
    std::os::unix::fs::symlink("../../shared/ci.yml", dir.join(".github/workflows/ci.yml"))
        .unwrap();

    let text = stdout(&botica(&dir, &[]));
    assert!(
        text.contains("review/tests/REVIEW.md:1:1: error [review-coverage-current]"),
        "{text}"
    );
    assert!(text.contains("is not a regular file"), "{text}");
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_in_a_parent_folder_is_refused_without_showing_what_it_reaches() {
    let dir = project_in("review-coverage-current", "parent-link", Some(SELECTED));
    write(&dir, "outside/ci.yml", "secret: [unparsed\n");
    write(
        &dir,
        ".github/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block(CI)),
    );
    std::fs::create_dir_all(dir.join(".github")).unwrap();
    std::os::unix::fs::symlink("../outside", dir.join(".github/workflows")).unwrap();

    let text = stdout(&botica(&dir, &[]));
    assert!(
        text.contains("is not a regular file of the project"),
        "{text}"
    );
    assert!(!text.contains("secret"), "{text}");
}

#[test]
fn the_roles_in_gitlab_review_are_read_when_only_that_folder_exists() {
    let dir = project_in("review-coverage-current", "gitlab", Some(SELECTED));
    write(&dir, ".github/workflows/ci.yml", CI);
    write(
        &dir,
        ".gitlab/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block("jobs: {}\n")),
    );

    let text = stdout(&botica(&dir, &[]));
    assert!(
        text.contains(".gitlab/review/tests/REVIEW.md:9:1: error [review-coverage-current]"),
        "{text}"
    );
}

#[test]
fn both_folders_of_roles_are_reported_as_review_check_refuses_them() {
    let dir = project_in("review-coverage-current", "both", Some(SELECTED));
    write(&dir, ".github/workflows/ci.yml", CI);
    let role = format!("{ROLE}{}", block(CI));
    write(&dir, ".github/review/tests/REVIEW.md", &role);
    write(&dir, ".gitlab/review/tests/REVIEW.md", &role);

    let output = botica(&dir, &[]);
    let text = stdout(&output);
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("both review directories exist"), "{text}");
}

#[test]
fn a_missing_role_is_reported_at_its_path() {
    let dir = project_in("review-coverage-current", "missing", Some(SELECTED));
    write(&dir, ".github/workflows/ci.yml", CI);
    std::fs::create_dir_all(dir.join(".github/review")).unwrap();

    let text = stdout(&botica(&dir, &[]));
    assert!(
        text.contains(".github/review/tests/REVIEW.md:1:1: error [review-coverage-current]"),
        "{text}"
    );
    assert!(text.contains("missing trusted role"), "{text}");
}

/// A repository whose configuration sits in `packages/app`, with a block at its root that `ci`
/// makes current. The files of the same names in the subfolder would give another result.
fn configured_below_the_git_root(name: &str, ci: &str) -> PathBuf {
    let dir = project_in("review-coverage-current", name, None);
    write(&dir, "packages/app/botica.toml", SELECTED);
    write(&dir, "packages/app/src/app.py", "x = 1\n");
    write(&dir, ".github/workflows/ci.yml", CI);
    write(
        &dir,
        ".github/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block(ci)),
    );
    dir
}

#[test]
fn a_configuration_below_the_git_root_reads_the_roles_and_the_sources_of_the_git_root() {
    let dir = configured_below_the_git_root("below-current", CI);
    write(
        &dir,
        "packages/app/.github/review/tests/REVIEW.md",
        &format!("{ROLE}{}", block("jobs: {}\n")),
    );

    let output = botica(&dir.join("packages/app"), &[]);
    assert!(output.status.success(), "{}", stdout(&output));
}

#[test]
fn a_configuration_given_by_its_path_reads_the_git_root() {
    let dir = configured_below_the_git_root("below-config", "jobs: {}\n");
    for (from, config, shown) in [
        (".", "packages/app/botica.toml", ".github"),
        ("packages/app", "botica.toml", "../../.github"),
    ] {
        let text = stdout(&botica(&dir.join(from), &["--config", config]));
        assert!(
            text.lines().any(|line| line.starts_with(&format!(
                "{shown}/review/tests/REVIEW.md:9:1: error [review-coverage-current]"
            ))),
            "{text}"
        );
    }
}

#[test]
fn a_path_in_extend_ignores_silences_a_role_above_the_configuration() {
    let dir = configured_below_the_git_root("below-ignored", "jobs: {}\n");
    let config = format!(
        "{SELECTED}\n[rules.review-coverage-current]\n\
         extend-ignores = [\"**/.github/review/tests/REVIEW.md\"]\n"
    );
    write(&dir, "packages/app/botica.toml", &config);

    for from in ["packages/app", "packages/app/src"] {
        let output = botica(&dir.join(from), &[]);
        assert!(output.status.success(), "{}", stdout(&output));
    }
}

#[test]
fn a_stale_block_of_the_git_root_is_shown_from_the_working_directory() {
    let dir = configured_below_the_git_root("below-stale", "jobs: {}\n");
    for (from, shown) in [
        ("packages/app", "../../.github"),
        ("packages/app/src", "../../../.github"),
    ] {
        let output = botica(&dir.join(from), &[]);
        let text = stdout(&output);
        assert!(!output.status.success(), "{text}");
        assert!(
            text.lines().any(|line| line.starts_with(&format!(
                "{shown}/review/tests/REVIEW.md:9:1: error [review-coverage-current]"
            ))),
            "{text}"
        );
    }
}
