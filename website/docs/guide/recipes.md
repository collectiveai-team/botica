---
title: Recipes
---

# Recipes

```bash
botica recipe list             # the recipes of the binary and of recipes/, with what each extends and lists
botica recipe show base-python # a recipe with the rules and the exports of the recipes it extends
botica recipe check base base-python   # how the project differs from the recipes
botica recipe install base base-python # adds what the repository lacks
botica recipe install ci-node --set cooldown-days=14  # with the value of a parameter
```

## A recipe

A recipe is a list of the rules and the exports that a repository of some kind has. It is a file
`<name>.toml`, and every key is optional:

```toml
# recipes/base-python.toml
description = "A Python project"
extends = ["base"]
rules = ["no-utils", "log-no-print"]
judgment = ["test-through-interface"]
exports = ["agents-md", "abide"]
```

`extends` names the recipes whose lists come first. `rules` lists the rules that are not judgment
rules and `judgment` lists the judgment rules, each by slug, code or alias. `exports` names
`agents-md` or `abide`, the formats of `botica rules export`. `agents` names the agents that the
skills are installed for: `opencode`, `claude-code` or `codex`. A list names an entry once, and
recipes that extend one another in a circle are an error.

## Steps

A recipe also declares steps that prepare the repository:

```toml
[[skills]]                  # skills to install with `npx skills add <source> --skill <name>`
source = "mattpocock/skills#v1.2.3"
names = ["tdd", "grilling"]

[[files]]                   # a file to add from a template
path = "prek.toml"
template = "files/prek-base.toml"

[[sections]]                # a section of a file, which starts with the marker
path = "AGENTS.md"
marker = "## Botica rules"
template = "sections/botica-rules.md"

[[links]]                   # a symbolic link to add
path = "CLAUDE.md"
target = "AGENTS.md"

[[tools]]                   # packages to add with `uv add --dev`, `pnpm add -D` or `npm install -D`
manager = "uv"
packages = ["ruff", "pytest"]

[[gitignore]]               # lines to add to .gitignore, and lines of the whitelist to remove
lines = [".env", ".tmp/"]
unignore = ["skills-lock.json"]
```

A `template` is a file of the folder of the recipes: under `files/` for a `[[files]]` step and under
`sections/` for a `[[sections]]` step, at any depth, and a recipe does not load when the template of
one of its steps is missing. The recipes of a folder share its templates, and the templates of the
built-in recipes are in `catalog/recipes/files/` and `catalog/recipes/sections/`. A recipe of a project
finds only the templates of its own `recipes/`.

A `path` is relative to the root of the project, without `.` or `..`. A recipe names a skill once, a
file path once and a marker of a path once. The steps of the recipes it extends come first, a step
that two recipes list the same stays where it first is, and a skill that two recipes take from
different sources is taken over by the later recipe, with a warning on stderr. `list` and `show`
print the steps, `check` compares them with the project, and `install` writes the selection, then
adds the files, the sections, the links, the lines of `.gitignore`, the tools and the skills.

The selection is the `rules` and `judgment` lists of the recipes. In a project with no configuration
of botica, `install` writes them to the `select` of a new `botica.toml` (the line `selection
botica.toml: added`); `botica lint`, the hooks of `prek.toml` and the editor read that list, and the
hooks pass no `--select`. The new `botica.toml` lists the names of the recipes in `installed` of
`[recipes]`. A `botica.toml` or a `[tool.botica]` of `pyproject.toml` that exists is left as it is:
`ok` when its `select` lists every rule, `pending` with the rules it lacks otherwise; `installed` is
added to it by hand.

A `[[links]]` step has the `path` of the link and its `target`, which is the text of the link:
relative to the folder of the link, so `../.agents/skills` for `.claude/skills`. A target is not
empty, does not start with `/` and has no empty part or `\`. A recipe names a link path once.

A `[[tools]]` step has a `manager` (`uv`, `pnpm` or `npm`), the packages to add, and optionally a
`group`, `dev` when it is absent. For uv a package is a name that starts with a letter or a digit
and has letters, digits, `.`, `_` and `-`, and may go on with extras, version specifiers and a
marker: `blockbuster>=1.5,<1.6` or `pytest-memray ; sys_platform != 'win32'`. A URL
(`name @ url`) is not accepted. A recipe names a package once, and `My_Pkg` and `my-pkg>=1` are the same package. A
group is a name. Two recipes of a chain, or two recipes named together, that ask for the same
package ask for it with the same requirement, or `show`, `check` and `install` fail with 2 before
anything is written: `ruff` and `ruff>=0.14` are different requirements. `install` passes the
requirement to `uv add` as it is written; `check` and `install` count a package as present when
`pyproject.toml` declares its name, with any versions or marker.

For `pnpm` and `npm` a package is a name of the npm registry, optionally with a scope, and
optionally followed by `@` and a range: `knip`, `@biomejs/biome`, `typescript@^6`. A tag, a URL, a
path or an alias (`npm:`) is not accepted. The group is `dev`, the `devDependencies` of
`package.json`, and no other.

A `[[gitignore]]` step has `lines` and `unignore`, and needs one of them. A line is one line of text
that is not empty, and a recipe lists it once, across its steps. `unignore` names lines to remove
from `.gitignore`, and the only line it accepts is `skills-lock.json` ([ADR 0006](https://github.com/collectiveai-team/botica/blob/main/docs/adr/0006-external-rules-and-recipes.md)); `lines` does not
accept it (CES-107).

## Parameters

A recipe declares the parameters that its templates write:

```toml
[params.cooldown-days]
description = "The days that a new release of a dependency waits before a package manager or dependabot takes it"
kind = "days"
default = 7
```

A template writes the value as `{{ param.cooldown-days }}`. The name is kebab-case, `description` is
one line for `show`, and `choices`, when present, lists the values it may take, the default among
them. `kind` is `text` when absent, or one of two kinds whose views spare the template any
arithmetic or condition:

| Kind | Value | Views |
| --- | --- | --- |
| `text` | one line | none |
| `days` | a whole number | `{{ param.<name>.minutes }}`, `{{ param.<name>.seconds }}` |
| `version` | a version or a range (`1.30.1`, `5`), or empty | `{{ param.<name>.at }}`: `@<value>`, or nothing when the value is empty |

So a template that pnpm reads writes `minimumReleaseAge: {{ param.cooldown-days.minutes }}`, and
one that runs a tool with `uvx` writes `uvx zizmor{{ param.zizmor-version.at }}`: an empty version
runs the tool unpinned, as `uvx zizmor`. A version written without `.at` needs a value, and an
empty one fails. Only `{{ param.` is replaced, so the `${{ github.ref }}` of a workflow stays.

The value comes from `--set <name>=<value>` of `install`, else from the configuration, else from
the default:

```toml
[recipes.params]
cooldown-days = 14
```

Two recipes of a chain may declare a name the same, and not differently. A template that writes a
name that no recipe of its chain declares, a `--set` that none of the named recipes declares, a
name of `[recipes.params]` that no recipe at all declares, and a value that does not fit its kind
or its choices fail the command with 2 before anything is written. A name of `[recipes.params]`
that another recipe declares is left for that recipe. A parameter changes a value inside a
template, never whether a step runs.

Every chain also has `botica-version`, which botica declares and a recipe cannot: its default is
the release of the binary that runs `install`, so the `rev` of the mirror `botica-pre-commit` and
each `uvx botica@` of the templates ask for the rules of that release. Each tool that a built-in
template runs with `uvx` or `npx` reads its version from a parameter, whose default is an exact
version:

| Parameter | Recipe | Template | Default |
| --- | --- | --- | --- |
| `botica-version` | botica | `prek.toml`, `abide.yml`, `conventional-commits.yml`, `commit-policy.yml`, `mutants-rust.yml` | the release of the binary |
| `jscpd-version` | `base` | `prek.toml` | `5.4.3` |
| `abide-version` | `base` | `abide.yml` | `0.0.11` |
| `zizmor-version` | `ci` | `zizmor.yml` | `1.33.1` |
| `prek-version` | `ci-python`, `ci-botica-update`, `iac-terraform` | `tests.yml`, `botica-update.yml`, `terraform.yml` | `0.5.12` |
| `pyrefly-version` | `base-python` | `prek.toml` | `1.5.0` |
| `deptry-version` | `base-python` | `prek.toml` | `0.25.1` |
| `falsegreen-version` | `python-test-smells` | `prek.toml` | `0.9.2` |
| `griffe-version` | `ci-api-compat-python` | `api-compat-python.yml` | `2.4.1` |
| `asyncapi-cli-version` | `ci-asyncapi-compat` | `asyncapi-compat.yml` | `6.3.1` |
| `checkov-version` | `iac-terraform` | `terraform.yml` | `3.4.12` |
| `glsec-version` | `ci-gitlab` | `.gitlab/ci/glsec.yml` | `1.25.0` |
| `osv-scanner-version` | `ci-python-gitlab`, `ci-rust-gitlab`, `ci-node-gitlab`, `ci-go-gitlab` | `.gitlab/ci/osv-scanner.yml` | `2.2.1` |
| `renovate-version` | `ci-python-gitlab`, `ci-rust-gitlab`, `ci-node-gitlab`, `ci-go-gitlab` | `.gitlab/ci/renovate.yml` | `39` |

A hook with a `rev` has no parameter: `prek update` moves it. `prek update` leaves the other
versions of botica as they are, and `ci-botica-update` moves them with the `rev` of the mirror.
`cargo-mutants-version` of `ci-mutants-rust` (`27.1.0`) and `gremlins-version` of `ci-mutants-go`
(`0.6.0`) are the versions that `cargo install` and `go install` build; no script moves them.

## Built-in recipes

The built-in recipes are in `catalog/recipes/` and are compiled into the binary; `botica recipe
list` prints each with its description, and `botica recipe show <name>` its steps. `base` also adds
the section `## Repo Workspace Defaults` to `AGENTS.md`, before `## Botica rules`, whose block
`install` fills with the judgment rules (the exports `agents-md` and `abide`); a new `AGENTS.md`
starts with that section. `base` selects rules in preview, among them `conventional-commits` and
`lockfile-committed`, so the `botica.toml` that `install` writes has `preview = true`; a
configuration that exists without it is `pending`. `lockfile-committed` comes from `base`, so it
reads the manifests of every ecosystem that it knows, also in a repository that names no `base-*`.
An agent is a recipe chosen by name, beside the others
(`botica recipe install base base-python agent-claude-code`). `agent-claude-code` names no agent
for the skills: `npx skills add --agent claude-code` writes in `.claude/skills/<name>`, which the
link `.claude/skills` makes a path inside `.agents/skills`, and fails with `ENOTDIR`.

`full-python` is the whole package of a Python project: it extends `base-python` and `ci-python`
and has no step of its own, so `botica recipe install full-python` does what `botica recipe install
base-python ci-python` does. Each language that has a `base-*` and a `ci-*` has its `full-*`. The
agent and the visibility of the repository stay apart: `botica recipe install full-python
agent-claude-code repo-public`. So does `ci-publish`, which only a library that publishes to PyPI
needs: `botica recipe install full-python ci-publish`.

`secrets-varlock` installs the skill `varlock` of `dmno-dev/varlock` and has no other step. A
person or an agent runs `varlock init --agent`, which writes a draft of `.env.schema` from
`.env.example`, from the variables that the code reads, or with one example variable; the skill
asks to review the draft with the user. `varlock init` keeps an `.env.schema` that exists and then
drafts nothing, so the recipe has no template of it. `base` ignores `.env` and keeps
`.env.schema` in git.

`python-strict-types` goes beside `base-python` and selects `pyrefly-strict` and `no-type-cast`,
two rules in preview. It writes no file: the `[tool.pyrefly]` of `base-python` is already in
`pyproject.toml`, and `botica recipe check` reports the fragment of `pyrefly-strict` until the
repository adds `preset = "strict"` and the kinds of `[tool.pyrefly.errors]` it names to it
(`botica explain pyrefly-strict` shows them).

`python-test-smells` selects `no-tautological-assert` and adds the hook `falsegreen` to `prek.toml`
and `[tool.falsegreen.severity]` to `pyproject.toml` (CES-124). The hook runs
`uvx falsegreen@<version> --staged --baseline`, with the version of the parameter
`falsegreen-version`, before each commit and fails on a finding of high confidence only. `D1`,
`D3`, `D5`, `D6` and `M2` are set to `"info"`: they are printed and never fail the hook. A
repository with tests already reported writes `.falsegreen-baseline.json` once with
`uvx falsegreen@<version> tests/ --write-baseline` and commits it. falsegreen reads the test files
that git stages, fixtures of tests that are wrong on purpose included: list them in `exclude` of
`[tool.falsegreen]`.

`testing-blockbuster` adds `blockbuster>=1.5,<1.6` to the `dev` group and has no other step. CES-127
asks a project whose code runs on asyncio to turn blockbuster on in its tests. The fixture that
turns it on names the package of the project, so the recipe writes no `tests/conftest.py`: the
topic `async-blocking` (`botica refs show async-blocking`) has the fixture to copy. Name the recipe
only for a project that runs asyncio.

`testing-hypothesis` adds `hypothesis` to the `dev` group and `.hypothesis/` to `.gitignore`, and
has no other step. The topic `property-based-testing` (`botica refs show property-based-testing`)
has the tests to copy.

`iac-terraform` is for a repository with Terraform or OpenTofu code (CES-129). It adds the hooks
`terraform_fmt`, `terraform_validate`, `terraform_tflint` and `terraform_trivy` of
pre-commit-terraform to `prek.toml`, writes `.tflint.hcl`, `.trivyignore`, `.checkov.yaml`, an
empty `.checkov.baseline` and `.github/workflows/terraform.yml`, and ignores the state and the
folders `.terraform`. Each hook downloads the version of its tool that its `--tool-version` names,
so the tools need not be installed; the parameters `terraform-version`, `tflint-version`,
`trivy-version` and `checkov-version` set the versions, and `prek-version` the version of prek
that `terraform.yml` runs with uvx. checkov runs only in `terraform.yml`, and
fails on a check that fails and is not in `.checkov.baseline`: in a repository with Terraform code,
run checkov once with `--create-baseline` and commit the file it writes (CES-129, Migration).

`ci-botica-update` moves the project to the newest release of botica. Its workflow
`.github/workflows/botica-update.yml` runs on Monday and by hand: `prek update --repo
https://github.com/collectiveai-team/botica-pre-commit` moves the `rev` of the mirror to the newest
release that is not a prerelease and is at least `cooldown-days` old (7 by default, the days of
`.github/dependabot.yml`), and `.github/scripts/botica_update.py`, which the recipe also writes and
`uv run --no-project` runs, writes that version in each `botica@<version>` of `prek.toml`,
`.pre-commit-config.yaml` and `.github/workflows/`, in the `rev` of the mirror in
`.pre-commit-config.yaml`, and in `botica-version` of `[recipes.params]` (`[tool.botica.recipes.params]` in
`pyproject.toml`). The change goes to one pull
request on the branch `chore/botica-update`, which a later run updates. The push and the pull request
need the secret `BOTICA_UPDATE_TOKEN`: a fine-grained personal access token of the repository with
read and write access to Contents, Pull requests and Workflows. The token of the workflow cannot push
a change to `.github/workflows/`, and a pull request that it opens runs no workflow, so the job
fails without the secret. Name the recipe only once the secret exists.

`security` selects the rules of CES-121 and has no step: `route-auth`, `jwt-verified` and
`no-token-in-web-storage`, and the judgment rule `short-lived-access-token`. A repository whose code
issues or checks credentials names it beside the others (`botica recipe install base base-python
security`). `route-auth` reads the routes of FastAPI and reports nothing until `[rules.route-auth]`
names in `dependencies` the functions that check the caller; `no-token-in-web-storage` reads
TypeScript and JavaScript; `jwt-verified` reads Python, TypeScript, JavaScript, Go and Rust; and
`short-lived-access-token` is judged on each edit of code in those languages.

`database-alembic` is for a Python project with the package `database` of CES-18. It adds
`[tool.alembic]` to `pyproject.toml`, with the migrations as a resource of the package
(`--set alembic-script-location=orders.database:migrations`), and a hook of prek, `alembic-check`,
that runs when a Python file under a `database/` folder changes. The hook migrates a SQLite
database of its own to the last migration and runs `alembic check`, which fails when a table
changed and no migration has the change. It exports the URL in the variable that the settings of
`database` read (`database-url-variable`, `APP_DATABASE_URL` by default). When the migrations need
the engine of production, `ALEMBIC_CHECK_URL` names an empty database of that engine, such as a
PostgreSQL service of the CI. alembic runs with `uv run`, from the environment of the project, so
alembic is a dependency of the project: the recipe adds no `[[tools]]`, which would make it a
development dependency. It also selects `db-no-create-all`.

What the recipes cannot say about themselves:

- A recipe has no condition, so `ci-docker` and `repo-public` add `docker.yml` also to a
  repository that has no `Dockerfile`: name them only when it has one, and `ci-python`, `ci-node`,
  `ci-go` or `ci-rust` only for a project of that ecosystem. The four add the same
  `.github/dependabot.yml` and `.github/workflows/osv-scanner.yml`, so a repository names one of
  them.
- `repo-private` leaves out the dependency review, which needs a paid plan on a private
  repository, and `docker.yml`, which pushes to GHCR and bills it. `docker.yml` signs a build
  provenance attestation of the image in a public repository only: GitHub attests artifacts of a
  private repository on Enterprise Cloud. `ci-automerge-public` needs the
  setting "Allow auto-merge" and a branch protection rule with required checks; without a required
  check the merge is immediate. `ci-automerge-private` is for a repository with no branch protection
  (a private one on the Free plan). Both merge a minor or major update that fixes an open security
  alert only when they can read the alerts: they need a GitHub App with the repository permissions
  "Dependabot alerts: read" and "Pull requests: read", installed on the repository, with its app ID
  in the variable `DEPENDABOT_APP_ID` and its private key in the secret
  `DEPENDABOT_APP_PRIVATE_KEY`. Set at the level of the organization, the two serve every
  repository on which the App is installed; a private repository on the Free plan cannot read the
  secrets and variables of the organization, so it sets them itself.
- The template of `pyproject.toml` of `base-python` has `readme = "README.md"`, so `uv add` fails
  to build a project that has no `README.md`.
- `base-python` appends `[tool.uv]` with `exclude-newer = "7 days"` to `pyproject.toml` (CES-128).
  A `pyproject.toml` that already has `[tool.uv]` would hold the table twice, so the step is
  `pending` and the setting is added by hand to the table that is there. The days are the parameter
  `cooldown-days` (7 by default), which the recipes of CI also write into
  `.github/dependabot.yml`.
- `base-python` selects the rules of heavy imports for both ranges of Python, and botica runs the
  ones whose `python` holds the `requires-python` of the project: `ruff-heavy-imports-in-function`
  before 3.15, `ruff-imports-at-top` and `no-eager-heavy-imports` from 3.15. The section of ruff
  is written in every project, so the code of ruff that depends on the range is the parameter
  `ruff-import-rule`: `TID253` by default, for a project that allows a version before 3.15 or
  whose `requires-python` sets no lower bound, and `PLC0415` for 3.15 or later
  (`--set ruff-import-rule=PLC0415`). The rest of the section holds in both ranges: the list of
  heavy libraries in `banned-module-level-imports` does nothing while `TID253` is not selected, and
  the section selects `TID251` and `TID252` instead of the family `TID`. A project of 3.15 installed
  without the parameter gets `TID253` on its `lazy import`, and `botica recipe check` reports the
  fragment of `ruff-imports-at-top`; a project before 3.15 or with no lower bound installed with
  `PLC0415` gets `PLC0415` on its imports inside functions, and `botica recipe check` reports the
  fragment of `ruff-heavy-imports-in-function`. The parameter `ruff-adapters` (`**/impl/**` by default) is the
  glob of the adapters, which import a heavy library at the top before 3.15; a project adds other
  folders to `per-file-ignores` by hand (`"coro/backends/**" = ["TID253"]`).
- The hooks of golangci-lint in `base-go` build it with the Go of the `PATH`: golangci-lint stops
  on a module whose `go` directive is newer than the Go that built it. A machine whose Go prek does
  not take as a Go of the system installs with another `go-preference` (`managed`, `only-managed`
  or `only-system`, the values of prek).
- `golangci-lint run` in `base-go` reports only the lines that changed since `HEAD`, and a second
  hook runs `unused` alone over the whole module: the commit that removes the last call of a
  function does not touch the line where `unused` reports it. govulncheck is in the stage that
  `govulncheck-stage` names, `manual` by default (`prek run --hook-stage manual govulncheck`),
  because it needs the network; `--set govulncheck-stage=pre-commit` runs it on each commit.
- The hooks of `cargo fmt` and `cargo clippy` in `base-rust` need the components `rustfmt` and
  `clippy` of the toolchain (`rustup component add rustfmt clippy`). The hook of cargo-shear needs
  rustc 1.95 or newer to build it: prek installs that toolchain once, with rustup, when the one of
  the `PATH` is older. `.cargo/config.toml` sets `global-min-publish-age`, which Cargo before 1.100
  ignores.
- `ci-rust` runs `cargo doc` with `-D rustdoc::broken_intra_doc_links`, which the hooks do not run,
  so a broken link of a doc comment fails in CI and not in the commit.
- `base-node` formats and lints with Biome, which replaces ESLint and Prettier (CES-58), and keeps
  ESLint for the three rules of `eslint-plugin-jsdoc` in `eslint.config.js` (CES-123). `install`
  leaves an existing configuration as it is, so a repository that runs ESLint and Prettier moves in
  the pull request that installs `base-node`: `biome migrate eslint --write` and
  `biome migrate prettier --write` carry their settings to `biome.json`, then Prettier and every
  rule of ESLint but the three of JSDoc are removed. The hooks of Biome, ESLint, `tsc` and `knip`
  run the packages of the project (`npx --no`), which the `tools` step adds to `package.json`.
  `knip.json` tells knip that `@biomejs/biome` is used, because only `prek.toml` runs it; a project
  with another configuration of knip (`knip.ts`) moves that line there and deletes `knip.json`,
  which knip would read first.
- `@typescript-eslint/parser`, which ESLint needs to read TypeScript, does not run with
  TypeScript 7, which ships no API, so the `tools` step asks for `typescript@^6`. A project already
  on TypeScript 7 keeps it as its `tsc` and installs the API of 6 beside it, as the release notes of
  TypeScript 7 give: `"typescript": "npm:@typescript/typescript6@^6.0.2"` and
  `"@typescript/native": "npm:typescript@^7.0.2"` in `devDependencies`.
- `base-node` writes `minimumReleaseAge` to `pnpm-workspace.yaml` (the cooldown of pnpm) and
  selects the rules of the cooldown of pnpm, npm and Yarn; each applies only to a project with the
  lockfile of its manager. A project of npm or Yarn writes `min-release-age` to `.npmrc` or
  `npmMinimalAgeGate` to `.yarnrc.yml` as the rule asks, and can delete `pnpm-workspace.yaml`.
- `tests.yml` of `ci-python`, `ci-node` and `ci-go` runs `prek run --all-files`, so in a
  repository that also names `iac-terraform` the hooks of Terraform run there and in
  `terraform.yml`. `SKIP: terraform_fmt,terraform_validate,terraform_tflint,terraform_trivy` in the
  `env` of the step of prek of `tests.yml` runs them once.
- `ci-api-compat-python`, `ci-openapi-compat` and `ci-asyncapi-compat` (CES-131) write a workflow
  with a placeholder: `PACKAGE`, the import name of the package, in `api-compat-python.yml`, `APP`,
  the module and the name of the FastAPI app, in `openapi-compat.yml`, and `ASYNCAPI`, the function
  that returns the AsyncAPI document, in `asyncapi-compat.yml`. The check fails until the
  placeholder is replaced. A pull request declares a break with the label `breaking-change`, which
  a recipe does not create: `gh label create breaking-change --description "Breaks a published
  interface"`, once per repository. A break shows on the pull request as a warning when the label is
  there, and as an error, with a failed job, when it is not. The parameters `griffe-version`
  and `asyncapi-cli-version` set the versions of griffe and `@asyncapi/cli`.
- `ci-mutants-rust`, `ci-mutants-go` and `ci-mutants-node` each write a workflow that tests the
  mutants of the code a pull request changes. The mutation job has `continue-on-error` and a
  `timeout-minutes`. On a ready, non-deferred PR, selection uses `botica review tier` from the
  pinned destination and runs mutation at medium or high risk. It needs no role definitions.
  An incomplete risk assessment blocks selection as a technical failure. A release without
  risk classification runs mutation conservatively. `mutants-rust.yml` runs `cargo mutants --in-diff` and
  then `botica lint --mutants`, which reports each mutant that survives on an added line as a
  finding of `mutant-survived` and records it in the history; a `botica-version` older than the
  release that has `--mutants` fails that step, and the job hides the failure. botica reads only
  the report of cargo-mutants, so `mutants-go.yml` (`gremlins unleash --diff`) and `mutants-node.yml`
  (`stryker run --incremental`) upload their reports as an artifact without botica ingestion.
  `mutants-node.yml` also runs on a push to main and keeps `reports/stryker-incremental.json` in the
  cache of Actions, where a pull request finds the results of its base; it runs the Stryker of the
  project, which installs `@stryker-mutator/core` with the plugin of its test runner and configures
  them in `stryker.config.json`.

## GitLab CI

Each recipe `ci-*` that writes `.github/workflows/`, except the three `ci-mutants-*`, has a
counterpart `ci-*-gitlab` that writes
`.gitlab-ci.yml` and `.gitlab/ci/` instead, for a project hosted on GitLab rather than GitHub:
`ci-gitlab`, `ci-python-gitlab`, `ci-rust-gitlab`, `ci-node-gitlab`, `ci-go-gitlab`,
`ci-docker-gitlab`, `ci-dependency-review-gitlab`, `ci-botica-update-gitlab`, `ci-publish-gitlab`,
`ci-api-compat-python-gitlab`, `ci-asyncapi-compat-gitlab` and `ci-openapi-compat-gitlab`, with a
`full-*-gitlab` and a `repo-*-gitlab` for each, as for GitHub. The two families never mix: a project
names the one it is hosted on.

`.gitlab-ci.yml` of `ci-gitlab` only includes `.gitlab/ci/*.yml` (`include: local:` with a wildcard),
so a recipe that adds a piece of CI never edits a file that another recipe wrote: it only adds its
own file under `.gitlab/ci/`, as a workflow of GitHub Actions does. Every job defaults to the stage
`test`; the recipes declare no `stages:` because their jobs are independent checks, and `ci-publish-gitlab`
orders its two jobs with `needs:` instead.

A few pieces have no file-for-file equivalent, because GitHub Actions and GitLab CI each lean on a
different platform feature or a different tool:

| GitHub | GitLab | Why |
| --- | --- | --- |
| zizmor | glsec | zizmor audits the syntax of GitHub Actions; [glsec](https://github.com/glsec/glsec) is the same kind of static audit, for `.gitlab-ci.yml` |
| Dependabot (`dependabot.yml`, `dependabot-automerge*.yml`) | Renovate (`renovate.json`, the job `renovate` of `.gitlab/ci/renovate.yml`) | GitLab has no built-in update bot; Renovate is self-hosted and holds the cooldown and the automerge of patch updates in one file, so `ci-*-gitlab` needs no separate automerge recipe |
| `dependency-review` (free on a public repository) | `ci-dependency-review-gitlab` (native Dependency Scanning, GitLab Ultimate) | GitLab's Dependency Scanning is a paid-tier feature on every visibility; the osv-scanner job of each `ci-*-gitlab` already scans the lockfile on every tier |
| PyPI Trusted Publishing (OIDC, `id-token: write`) | PyPI Trusted Publishing (OIDC, `id_tokens:`) | Same mechanism, different syntax; GitLab's protected environments, which scope who can publish, are a premium feature |
| `contains(github.event.pull_request.labels.*.name, ...)` | `$CI_MERGE_REQUEST_LABELS` | GitLab exposes the labels of a merge request as a predefined variable; no API call is needed |

`ci-botica-update-gitlab` needs the CI/CD variable `BOTICA_UPDATE_TOKEN` (a project access token
with the scopes `api` and `write_repository`), the GitLab equivalent of the GitHub secret of the
same name, and opens its merge request with the GitLab API instead of `gh pr create`.
`ci-botica-update-gitlab` and the `osv-scanner` and `renovate` jobs need a pipeline schedule (CI/CD
> Schedules), created by hand: `.gitlab-ci.yml` has no `cron` keyword.

## Recipes of a project

A project adds its own recipes in `recipes/` at its root, and a recipe of the project may extend a
built-in one. A recipe of the project with the id of a built-in one does not load, unless the configuration
lists the id:

```toml
[recipes]
replace = ["base-python"]
```

The recipes that a project uses are the ones that `installed` of `[recipes]` names, the ones of
`recipes/` and the recipes that these extend. The rule `recipe-conflict` (preview) resolves them
together in `botica lint --scope project` and reports two of them that ask for one package of a
`[[tools]]` step with different requirements, before `install` fails on them:

```toml
[recipes]
installed = ["base-python", "team"]
```

## List and show

`botica recipe list` prints each recipe with what it extends and how many rules, judgment rules and
exports its file lists, and where it comes from; a recipe with steps has a line with the number of
steps of each kind that it has: skills, files, sections, links, gitignore (the lines and the
unignored lines), tools and params. `botica recipe show <name>` prints the recipe with the lists of what it extends first, each
rule with its code, its summary and the recipe that lists it, and then the sections Skills, Files,
Sections, Links, Gitignore, Unignore, Tools and Parameters for the steps it has, and a section
Agents first when the recipe lists agents. A parameter shows its value, which is the one of
`[recipes.params]` or the default.

## Check

`botica recipe check <name>...` takes one or more names, as `install` does, and checks them as one
recipe: each step once, the warnings of the resolution on stderr and the names in the last line. It
takes the options of `botica lint` that select rules (`--select`, `--ignore`, `--config`). It prints
one line for each rule, fragment, export, file, section, link, line of `.gitignore`, unignored line,
tool and skill of the recipes, in that order, rules first, then judgment rules, fragments, exports,
files, sections, links, `gitignore`, `unignore`, tools and skills, and last one `conflict` line for
each package that the recipes and the ones the project uses (`installed` and `recipes/`) ask for
with different requirements, as `recipe-conflict` reports it:

```text
rule file-size-guard: ok
rule no-notebooks: differs: not selected
rule acme/deptry: ok
fragment prek.toml `acme/deptry`: differs: prek.toml lacks the configuration of deptry that `acme/deptry` needs: `botica explain acme/deptry` shows it
export agents-md: differs: cannot read `AGENTS.md`
file prek.toml: differs: does not exist
section AGENTS.md `## Botica rules`: differs: marker not in the file
link CLAUDE.md: differs: does not exist
gitignore .tmp/: differs: not in .gitignore
unignore skills-lock.json: differs: .gitignore still has the line
tool ruff: differs: not in pyproject.toml
skill tdd: differs: not in `skills-lock.json` and not in `.agents/skills/`
conflict ruff: differs: The recipes `team` and `base` ask for the package `ruff` as `ruff>=0.15` and as `ruff`: a package has one requirement across the recipes, and `botica recipe install` stops on them
base: 13 checked, 11 differ
```

A rule differs when it is not in the catalog, is not active (the reason is the one that `botica
rules --all` gives), is a judgment rule listed under `rules` or is not one listed under
`judgment`. A rule whose `python` does not hold the Python of the project is `ok, not active`, with
the reason, and does not differ ([a rule for some versions of
Python](../extend/rules.md#a-rule-for-some-versions-of-python)). A fragment is a line for each
configuration that an external implementation of a rule under `rules` declares; it differs when the
settings of its tool do not exist, cannot be read or lack the fragment, as `external-config` decides, and
a rule that is not active has its fragment checked too. A rule that is not in the catalog has none,
and neither has a rule whose `python` does not hold the Python of the project.
An export differs when `botica rules export --check` fails for it with its default file:
`AGENTS.md` for `agents-md` and `.abide/rubric.json` for `abide`. A file differs when its path is
not a file of the project. A section differs when its path is not a file, cannot be read, or its
text does not contain the marker. A link differs when its path does not exist, is not a symbolic
link, or is a link whose text is not the target. A tool of uv differs when `pyproject.toml` does not
exist or does not declare the package. It declares it in `project.dependencies`,
`project.optional-dependencies`, `dependency-groups` or `tool.uv.dev-dependencies`, under any
group, and the names are compared as `uv` does. A tool of pnpm or npm differs when `package.json`
does not exist or does not declare the package in `dependencies`, `devDependencies`,
`optionalDependencies` or `peerDependencies`, with any range. A line of `gitignore` differs when `.gitignore` does not exist, is
not a file, cannot be read, or has no line equal to it once the white space at its end is dropped. An
`unignore` line differs when `.gitignore` is not a file, cannot be read, or has a line equal to it
between white space; without a `.gitignore` it is `ok`. A skill differs when its name is not a key of `skills`
in `skills-lock.json` or `.agents/skills/<name>/SKILL.md` is not a file. The paths of files and
sections are from the root of the project, wherever the command runs. `check` does not read the
value of a parameter back from a file: a file that `install` wrote belongs to the repository, and a
value that a standard requires is the fragment of an external rule. The command exits with 1 when
something differs and with 2 when the recipe does not exist, the recipes do not load or a value of
`[recipes.params]` does not fit its parameter.

## Install

`botica recipe install <name>...` adds the files, then the sections, then the links, then the lines
of `.gitignore`, then the tools, then the skills of one or more recipes, from the root of the project, and prints
one line for each:

```text
file prek.toml: added
file other.toml: pending: exists and differs from the template `files/other.toml` of `base`
section AGENTS.md `## Botica rules`: added: appended to the file
link CLAUDE.md: added
gitignore .tmp/: added
unignore skills-lock.json: edited: removed the line from .gitignore
tool ruff: added
skill tdd: added
skill grilling: ok
base: 6 added, 1 ok, 1 pending, 1 edited
```

A file is written from its template when its path does not exist (`added`). A path that exists is
`ok` when it has the text of the template and `pending` otherwise; `install` does not change it.
The text of a template of a file or a section is the one with the values of the parameters. A
section is written to a new file, appended after a blank line to a file that has no marker (`added`),
and left alone when the file has the marker (`ok`); a path that is not a file or cannot be read is
`pending`. A path that ends in `.toml` gets the section only when the file is valid TOML before and
after: a file that is not, or a section that would define a table twice, leaves the step `pending`
and the file as it is. Running the command again changes nothing. A step that two of the named recipes share is
done once, and a name that is not a recipe fails the command with 2 before anything is written.

Each value of `--set` has a line `param <name>`. In a project with no configuration of botica, the
values go to `[recipes.params]` of the new `botica.toml` (`added`). A configuration that has the
value is `ok`, and one that lacks it or has another is `pending`: the run used the value of
`--set`, and the next run without it uses the configuration again.

A link is created, with the folders of its path, when its path does not exist (`added`), also when
its target does not exist. A path that holds a link with the text of the target is `ok`, and a path
that holds anything else is `pending`; `install` does not replace it. A folder that cannot hold the
link stops the command with 2.

The lines of `gitignore` are written to a `.gitignore` that does not exist, and the ones that a
`.gitignore` lacks are appended to it, after a line break when its last line has none (`added`). A
line that is there is `ok`, and a `.gitignore` that is not a file or cannot be read leaves each line
`pending`. An `unignore` line is removed from `.gitignore` wherever it is a whole line between white
space, and the rest of the file keeps its bytes (`edited`, counted apart in the summary when there
is one); without that line it is `ok`. `install` does not tell that a pattern such as `*.json`
ignores the manifest.

A package that `pyproject.toml` declares is `ok`. For the ones that it does not, `install` runs
`uv add --dev <package>...` (`--group <group>` for another group) in the root of the project, once
for each group, so `uv` has to be on the `PATH`. A package that is declared afterwards is `added`.
A project without `pyproject.toml` leaves each package `pending`, and `install` does not create
one. A call that fails for several packages is made again for each package, because `uv add` adds
none when one of them does not exist; the package that is still not declared is `failed`, with the
reason, as for the skills. The reason is the last line of stderr that starts with `cause:`, or its
last line, leaving out the lines that start with `hint:`.

A Node package that `package.json` declares is `ok`. For the ones that it does not, `install` runs
one `pnpm add --save-dev <package>...` or `npm install --save-dev <package>...` in the root of the
project, with the manager that the project uses: the one of its lockfile (`pnpm-lock.yaml`,
`package-lock.json`), else the one of the field `packageManager` of `package.json`, else the one
that the step names. Running another manager would write a second lockfile. A project of yarn or
bun leaves each missing package `pending`, and a project without `package.json` leaves each package
`pending`. A failed call is made again for each package, as for uv.

A skill is `ok` when `.agents/skills/<name>/SKILL.md` is a file. For the skills that are not,
`install` runs `npx skills add <source> --agent <agents> --yes --json --skill <name>...` in the root of the
project, once for each source, so `npx` has to be on the `PATH`. The agents are the ones that the
named recipes list, each once and in the order they come, and `opencode` when none lists one. A skill that is there afterwards is
`added`. A skill that is not, because the call failed, could not run, or did not install it, is
`failed`, with the reason, and the summary ends with the number of failures:

```text
skill tdd: failed: `npx skills add mattpocock/skills#v1.2.3` exited with code 1: Failed to clone repository: fatal: Remote branch v1.2.3 not found in upstream origin
base: 0 added, 0 ok, 0 pending, 1 failed
```

`--json` makes `npx` write a JSON array to stdout. A skill that the array lists as `skipped` is
`failed` with the reason of the entry (`` `npx skills add mattpocock/skills` skipped it: No matching
skill found in source ``). When the call fails, the reason is the first line of the `error` of the
first `failed` entry followed by the last `fatal:` or `error:` line below it. Without such an entry,
the reason is the last line of stderr that starts with `cause:`, or its last line, without ANSI
sequences and without the lines that start with `hint:`.

The other sources still run, and the files and the sections are already written. `skills-lock.json`
is written by the CLI of skills. The command exits with 1 when a step is pending or a skill
failed, and with 2 for an error that stops it.
