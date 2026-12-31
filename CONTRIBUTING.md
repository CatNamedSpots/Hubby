# Contributing

1. Select an unblocked roadmap entry. Check for an existing issue by its roadmap ID before creating another.
2. Agree on the relevant module contract and acceptance scenarios. Open one small issue using the [implementation template](.github/ISSUE_TEMPLATE/implementation.md).
3. Start a focused branch such as feature/01.1-desktop-shell. Avoid unrelated refactors.
4. Test observable behaviour, including failure paths. Keep live provider tests separate. Record the exact commands and unavailable checks.
5. Request independent review against the cited contracts. Link the GitHub issue and preserve its roadmap ID in the pull request.

The first milestone establishes executable build and test commands. Until then, verify Markdown links, issue references and scope. Consult [AGENTS.md](AGENTS.md) for shared engineering conventions.

See [M01 publication instructions](docs/issues/PUBLISH.md) for the duplicate checks and GitHub CLI commands.
