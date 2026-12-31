# Hubby

A local-first desktop reader for YouTube channels and RSS/Atom feeds. Follow selected sources, browse a chronological timeline and search the items your computer has collected.

**Status** · Foundation complete. M02 awaits owner approvals. The first target is Kubuntu.

## Start here

| Document | What it covers |
|---|---|
| [Product](docs/PROJECT.md) | V1 scope, limitations and release criteria |
| [Contracts](docs/CONTRACTS.md) | Shared behaviour, failure handling and verification |
| [Architecture](docs/ARCHITECTURE.md) | Resource ownership and module collaboration |
| [Roadmap](docs/ROADMAP.md) | 12 milestones and 26 issue candidates |
| [Foundation](docs/modules/M01-foundation.md) | The first executable milestone |
| [Contributing](CONTRIBUTING.md) | How to propose, implement and review a change |

Start with the [readiness audit](docs/READINESS.md) and [02.1](docs/issues/02.1.md). Local issue numbers identify roadmap entries independently of GitHub issue numbers.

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

At M01 the graph should contain only `hub-core`. The library currently exports no API.
The test command checks compilation and documentation tests until there are
application behaviours to exercise. Keep the workspace `Cargo.lock` for 01.2.

### Desktop shell

On Kubuntu install the Rust toolchain above, Node.js with npm (tested with
24.22.2 and 12.2.2), and the native build prerequisites.

```sh
sudo apt update
sudo apt install -y \
  build-essential \
  pkg-config \
  libglib2.0-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev

cargo fetch --locked
npm ci
```

From a clean checkout, build the local page before compiling the host.
These are the commands for 01.2 with `package-lock.json` and `Cargo.lock`.
After initial setup use `npm ci --offline` to reinstall from cache and set
`CARGO_NET_OFFLINE=true` to prevent registry access.

```sh
npm run check
npm test
npm run build
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked -p hubby
./target/debug/hubby
```

The host embeds `dist/index.html` and `dist/app.js`. Rebuild the frontend
after editing it. No development server is needed. To check packaging in
a disposable copy, move `dist` aside after building and repeat the Cargo
build without running npm. It must fail with a missing asset message.

For the Kubuntu check, disconnect networking after setup, launch the built
executable in a desktop session, verify one window with the Hubby heading,
close it and confirm the process exits successfully. Record the OS and
result separately from headless tests.

## 01.2 verification

Use Bash, awk, Git, the Linux prerequisites above, Rust 1.101.0 with
rustfmt and Clippy, and Node 24.22.2 with npm. GitHub Actions uses the same
two commands on Ubuntu 24.04 with read-only repository access.

```sh
scripts/verify setup
scripts/verify
```

Setup needs registry access to populate the Cargo and npm caches. Verification
uses offline package resolution, reinstalls `node_modules` from the lockfile,
rebuilds `dist` and writes Cargo outputs to the target directory. It stops at
the first failure, prints the step and returns a nonzero status. For C23,
run the second command in each of two fresh checkouts with the same populated
caches and separate empty target directories. No graphical session is needed.

The core check reads Cargo's depth-prefixed package tree across all targets,
including build and development edges. It reports the path from `hub-core` to
the desktop host or a Tauri package. Run `scripts/negative-controls` after setup
when changing failure handling. It tests committed HEAD in a temporary directory
using an indirect Tauri fixture, a wrong heading, a failing Rust assertion and
removed frontend assets. It rejects unexpected success and unrelated failures.
Use `scripts/verify package` to repeat just the embedded application build
without regenerating frontend assets.

### Manual Kubuntu smoke test

CI leaves this check **not run**. Follow the offline launch and close procedure
above on Kubuntu and report the OS, window count, heading and exit status
separately. If a desktop is unavailable, record the check as pending.
