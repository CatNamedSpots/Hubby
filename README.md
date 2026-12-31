# Hubby

A local-first desktop reader for YouTube channels and RSS/Atom feeds. Follow selected sources, browse a chronological timeline and search the items your computer has collected.

**Status** · Foundation in progress. The first target is Kubuntu.

## Start here

| Document | What it covers |
|---|---|
| [Product](docs/PROJECT.md) | V1 scope, limitations and release criteria |
| [Contracts](docs/CONTRACTS.md) | Shared behaviour, failure handling and verification |
| [Architecture](docs/ARCHITECTURE.md) | Resource ownership and module collaboration |
| [Roadmap](docs/ROADMAP.md) | 12 milestones and 26 issue candidates |
| [Foundation](docs/modules/M01-foundation.md) | The first executable milestone |
| [Contributing](CONTRIBUTING.md) | How to propose, implement and review a change |

Start with [01.1, the desktop shell](docs/issues/01.1.md), then [01.2, build and verification](docs/issues/01.2.md). Local issue numbers identify roadmap entries independently of GitHub issue numbers.

Licence · [MIT](LICENSE)

## 01.1 development

For the isolated core, install stable Rust with Cargo, rustfmt and Clippy
(tested with Rust 1.101.0). Run from the repository root without a display,
Node or WebKitGTK.

```sh
cargo fmt --all --check
cargo test --locked -p hub-core
cargo tree --locked -p hub-core --edges all
cargo clippy --locked -p hub-core --all-targets -- -D warnings
```

The graph should contain only `hub-core`. The library currently exports no API.
The test command checks compilation and documentation tests until there are
application behaviours to exercise. Keep the workspace `Cargo.lock` for 01.2.
