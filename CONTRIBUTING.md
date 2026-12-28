# Contributing to botica

This guide covers how to set up a checkout, run the tests and propose a change. The
[code of conduct](CODE_OF_CONDUCT.md) applies in every space of the project. Report a vulnerability
as [`SECURITY.md`](SECURITY.md) says, never in a public issue.

## Before you start

- For a bug, open an [issue](https://github.com/collectiveai-team/botica/issues) with the template
  "Bug report".
- For an idea or a question, open a
  [discussion](https://github.com/collectiveai-team/botica/discussions).
- For a new standard, start a thread in the category `standards` of the discussions. The steps are in
  [Propose or change a standard](https://collectiveai-team.github.io/botica/standards/#propose-or-change-a-standard).

The [README](README.md#this-repository) lists what each folder holds, [`GLOSSARY.md`](GLOSSARY.md)
defines the terms, and [`docs/adr/`](docs/adr/) records the design decisions.

## Set up

You need:

- [Rust](https://rustup.rs/), the stable toolchain with `rustfmt` and `clippy`;
- [uv](https://docs.astral.sh/uv/), which installs the Python tools (the scripts need Python 3.11 or
  newer);
- Node.js, for the tests of the Node SDK and the hook `jscpd` (CI uses Node.js 24);
- Go, for the tests of the Go SDK and the hook `skill-validator`;
- [prek](https://prek.j178.dev/), which runs the hooks of `prek.toml`.

Fork the repository, clone your fork, and run from its root:

```bash
rustup toolchain install stable --component rustfmt --component clippy
uv sync --locked
uv tool install prek
prek install --hook-type pre-commit --hook-type commit-msg
cargo build --locked -p botica-cli    # the binary is target/debug/botica
```

The hooks of botica run the botica of your checkout, so the first commit after a change to `crates/`
or `catalog/` compiles it, and a change that does not compile fails them.

## Test

Run the checks that cover your change:

| Change | Command |
|---|---|
| Any file | `prek run --all-files` |
| Rust code or the catalog | `cargo fmt --all --check` |
| | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| | `cargo test --workspace --locked --no-fail-fast` |
| The scripts or the site | `uv run pytest` |
| The site | `scripts/build_site.sh` |
| The code of a topic in `catalog/references/` | `scripts/check_references.sh` |
| The Go SDK | `go vet ./... && go test ./...`, in `sdk/go` |
| A skill in `skills/` | `prek run skill-validator --all-files` |

Some Rust tests skip themselves when a tool such as `ruff`, `actionlint` or `zizmor` is missing.
[`docs/develop.md`](docs/develop.md) lists the variables that make them fail instead, as in CI, and
describes the other jobs of CI.

## Propose a change

1. Create a branch from `main`. A pull request carries one intent.
2. Make the change with its tests. A change to a command also updates its page in `website/docs/`.
   A change that adds a rule follows the steps in [`docs/develop.md`](docs/develop.md).
3. Write each commit subject as a [Conventional Commit](https://www.conventionalcommits.org/), for
   example `fix(cli): report the path of an unreadable file`. The types are `feat`, `fix`, `docs`,
   `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore` and `revert`.
4. Leave out lines that name an AI tool as author or co-author, such as `Co-authored-by: Claude` or
   `Generated with`. The hook `no-ai-coauthorship` and the workflow `commit-policy` reject them.
5. Run the checks of the section [Test](#test).
6. Open a pull request against `main`. Its title is also a Conventional Commit, which CI checks.
   Fill in the template: the summary, the related issue, the acceptance criteria, the evidence with
   the commands you ran, and the merge danger. A change to a standard uses
   [`standard.md`](.github/PULL_REQUEST_TEMPLATE/standard.md) instead.

Open the pull request as a draft while you work on it, and mark it as ready when it can be reviewed.
Fix the checks that your change breaks, and answer the comments of the review on the pull request.

Two workflows need secrets that a pull request from a fork does not get. The job `judgment rules` of
`.github/workflows/abide.yml` fails on it, whatever the change, and the roles of
`.github/workflows/review.yml` do not run. Neither needs a fix from you.

Contributions are published under the [MIT license](LICENSE) of the project.
