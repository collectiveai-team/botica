use super::tier;
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub(super) fn classification(
    assessment: &tier::Assessment,
    plan: &Value,
    limit: usize,
) -> Result<Value> {
    let mut changes = Vec::new();
    let mut remaining = limit;
    for selection in botica_core::review::state::diff_selections(plan)? {
        let mut arguments = vec![
            "diff".to_owned(),
            "--no-ext-diff".into(),
            "--no-textconv".into(),
            "--no-renames".into(),
            selection.from.clone(),
            selection.to.clone(),
            "--".into(),
        ];
        arguments.extend(
            selection
                .paths
                .iter()
                .map(|path| format!(":(top,literal){path}")),
        );
        let bytes = if selection.paths.is_empty() {
            Vec::new()
        } else {
            assessment.git.read_limited(
                &arguments.iter().map(String::as_str).collect::<Vec<_>>(),
                remaining,
            )?
        };
        remaining = remaining.saturating_sub(bytes.len());
        changes.push(json!({"from":selection.from,"to":selection.to,
            "diff":String::from_utf8(bytes).context("diff is not UTF-8")?}));
    }
    Ok(json!(changes))
}

pub(super) fn collect(assessment: &tier::Assessment, plan: &Value, limit: usize) -> Result<Value> {
    let mut pairs = BTreeSet::new();
    for comparison in botica_core::review::risk_comparisons(&plan["risk"]) {
        ensure!(
            comparison["evidence"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|file| file["kind"] == "text"),
            "non-text change context is unavailable"
        );
        pairs.insert((
            comparison["from"]
                .as_str()
                .context("missing comparison base")?,
            comparison["to"]
                .as_str()
                .context("missing comparison result")?,
        ));
    }
    let mut changes = Changes::new(limit);
    for (from, to) in pairs {
        let bytes = assessment.git.read_limited(
            &[
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                "--no-renames",
                from,
                to,
                "--",
            ],
            limit,
        )?;
        changes.add(
            from,
            to,
            String::from_utf8(bytes).context("diff is not UTF-8")?,
        )?;
    }
    Ok(json!(changes.entries))
}

/// The distinct diffs of a change. The branch and integration comparisons name different objects
/// but give the same hunks when the destination did not touch the lines around the change.
struct Changes {
    remaining: usize,
    entries: Vec<Value>,
}

impl Changes {
    fn new(limit: usize) -> Self {
        Self {
            remaining: limit,
            entries: Vec::new(),
        }
    }

    fn add(&mut self, from: &str, to: &str, diff: String) -> Result<()> {
        let comparison = json!({"from":from,"to":to});
        if let Some(comparisons) = self
            .entries
            .iter_mut()
            .find(|entry| {
                entry["diff"]
                    .as_str()
                    .is_some_and(|sent| same_hunks(sent, &diff))
            })
            .and_then(|entry| entry["comparisons"].as_array_mut())
        {
            comparisons.push(comparison);
            return Ok(());
        }
        self.remaining = self
            .remaining
            .checked_sub(diff.len())
            .context("the distinct diffs of the change exceed the context limit")?;
        self.entries
            .push(json!({"comparisons":[comparison],"diff":diff}));
        Ok(())
    }
}

/// Compares two diffs without their `index` lines: the blob IDs differ when the destination changed
/// another part of the file. Every content line of a hunk starts with a marker, never with `index`.
fn same_hunks(left: &str, right: &str) -> bool {
    fn lines(diff: &str) -> impl Iterator<Item = &str> {
        diff.split('\n').filter(|line| !line.starts_with("index "))
    }
    lines(left).eq(lines(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_equal_diff_is_sent_once_and_uses_the_limit_once() {
        let mut changes = Changes::new(10);
        changes.add("ancestor", "head", "12345678".into()).unwrap();
        changes.add("base", "tree", "12345678".into()).unwrap();
        assert_eq!(
            json!(changes.entries),
            json!([{"comparisons":[{"from":"ancestor","to":"head"},{"from":"base","to":"tree"}],
                "diff":"12345678"}])
        );
    }

    #[test]
    fn blob_ids_do_not_make_a_diff_distinct_but_line_numbers_do() {
        let diff = |blob: &str, line: u8| {
            format!("--- a/x\n+++ b/x\nindex {blob}..ffff 100644\n@@ -{line} +{line} @@\n-a\n+b\n")
        };
        let mut changes = Changes::new(1024);
        changes.add("ancestor", "head", diff("aaaa", 1)).unwrap();
        changes.add("base", "tree", diff("bbbb", 1)).unwrap();
        assert_eq!(changes.entries.len(), 1);
        changes.add("other", "tree", diff("aaaa", 9)).unwrap();
        assert_eq!(changes.entries.len(), 2);
    }

    #[test]
    fn different_diffs_are_all_sent_and_share_the_limit() {
        let mut changes = Changes::new(10);
        changes.add("ancestor", "head", "12345".into()).unwrap();
        changes.add("base", "tree", "67890".into()).unwrap();
        assert_eq!(changes.entries.len(), 2);
        assert!(changes.add("other", "head", "x".into()).is_err());
    }
}
