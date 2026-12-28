# Security policy

## Supported versions

Security fixes go into a new release of botica. Only the latest release is supported.

| Version | Supported |
|---|---|
| The [latest release](https://github.com/collectiveai-team/botica/releases/latest) | Yes |
| Any earlier release | No |

`botica --version` prints the version you run. Check that the problem is still there in the latest
release before you report it, if you can.

## Report a vulnerability

Report it in private, through GitHub:

1. Open the [form for a private report](https://github.com/collectiveai-team/botica/security/advisories/new).
   It is also under **Security**, **Report a vulnerability**, and needs a GitHub account.
2. Describe the vulnerability and submit the form. Only you and the maintainers can read the report.

Do not open a public issue, discussion or pull request about it before a fix is released.

Include in the report:

- the version of botica, how you installed it, and your operating system;
- the part it affects: the command, the rule, the recipe, the SDK or the workflow;
- the steps to reproduce it, with the smallest configuration and files that show it;
- what an attacker gains, and what access they need first;
- a fix or a workaround, if you know one.

Remove secrets and personal data from the files and the output you attach.

## What to expect

The maintainers handle reports on a best-effort basis and commit to no response time. They answer in
the private report, where you can also ask about its progress. A confirmed vulnerability is fixed in
a new release.

## Vulnerabilities in dependencies

`osv-scanner` checks the dependencies of this repository
([workflow](.github/workflows/osv-scanner.yml)). Report a vulnerability of a dependency to the
project that maintains it, and report it here when botica exposes it to an attacker.
