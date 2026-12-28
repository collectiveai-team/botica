#![allow(dead_code)]

pub mod builtin;
pub mod codeowners;
pub mod external;
pub mod external_rule;
pub mod fresh_rule;
pub mod git_remote;
pub mod history;
pub mod judgment;
pub mod lsp;
pub mod mutants;
pub mod new_rule;
pub mod node;
pub mod project_catalog;
pub mod recipes;
pub mod record;
pub mod refs;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub fn project_in(group: &str, name: &str, config: Option<&str>) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(group)
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".git")).expect("create the project");
    if let Some(text) = config {
        fs::write(dir.join("botica.toml"), text).expect("write the config");
    }
    dir
}

pub fn write(dir: &Path, relative: &str, text: &str) {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().expect("has a parent")).expect("create parents");
    fs::write(path, text).expect("write the file");
}

pub fn write_bytes(dir: &Path, relative: &str, bytes: &[u8]) {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().expect("has a parent")).expect("create parents");
    fs::write(path, bytes).expect("write the file");
}

pub fn lines(count: usize) -> String {
    "x = 1\n".repeat(count)
}

/// A project whose `utils.py` breaks `no-utils` and whose `big.py` breaks `file-size-guard`.
pub fn project_with_two_findings(group: &str, name: &str, config: Option<&str>) -> PathBuf {
    let dir = project_in(group, name, config);
    write(&dir, "utils.py", "x = 1\n");
    write(&dir, "big.py", &lines(800));
    dir
}

/// `botica` in `dir`, with the `gh` of `.tmp/bin` before the one of the `PATH`.
pub fn with_fake_gh(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_botica"));
    command
        .args(args)
        .current_dir(dir)
        .env("FAKE_GH_ROOT", dir)
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.join(".tmp/bin").display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        );
    command
}

/// Which of the two rules that [`project_with_two_findings`] breaks reported.
pub fn rules_found(output: &Output) -> Vec<&'static str> {
    let text = stdout(output);
    ["no-utils", "file-size-guard"]
        .into_iter()
        .filter(|rule| text.contains(&format!("[{rule}]")))
        .collect()
}

pub fn botica(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_botica"))
        .arg("lint")
        .args(args)
        .arg("--no-astgrep")
        .current_dir(dir)
        .output()
        .expect("run botica")
}

/// A subcommand of botica other than `lint`, as given.
pub fn command(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_botica"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run botica")
}

/// The ids of the rules that reported, in the order of the output.
pub fn reported(dir: &Path, args: &[&str]) -> Vec<String> {
    let mut all = vec!["lint", "."];
    all.extend(args);
    stdout(&command(dir, &all))
        .lines()
        .filter_map(|line| line.split_once('[')?.1.split_once(']'))
        .map(|(rule, _)| rule.to_owned())
        .collect()
}

/// A shell script `ext.sh` that speaks the extension protocol and answers every `lint/files` with
/// `replies_with` (the items of the `diagnostics` array).
pub fn fake_extension(dir: &Path, replies_with: &str) {
    write(
        dir,
        "ext.sh",
        &format!(
            r#"while IFS= read -r line; do
  case "$line" in
    *'"initialize"'*) printf '%s\n' '{{"jsonrpc":"2.0","id":1,"result":{{"rules":[{{"id":"ext-rule","languages":["python"]}}]}}}}' ;;
    *'"lint/files"'*) printf '%s\n' '{{"jsonrpc":"2.0","id":2,"result":{{"diagnostics":[{replies_with}]}}}}' ;;
    *'"shutdown"'*) printf '%s\n' '{{"jsonrpc":"2.0","id":3,"result":null}}'; exit 0 ;;
  esac
done
"#
        ),
    );
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("UTF-8 output")
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("UTF-8 output")
}
pub mod extension;
