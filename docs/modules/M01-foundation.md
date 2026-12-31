# M01 · Project foundation

Stage 5 · Design contract for [01.1 and 01.2](../ROADMAP.md) · Kubuntu

Follow the [package boundaries](../ARCHITECTURE.md) and [C23–C26](../CONTRACTS.md). The goal is a desktop application that launches and closes, a Rust library that builds independently, and checks that catch a broken boundary.

## Module rule

Give each module one responsibility and one clear owner for any resource it changes. Specify inputs, observable outputs or side effects, failure behaviour and an isolated test. A module may expose several related operations. Split it when those operations need different owners or can change independently. Leave private helpers to the implementer.

## 01.1 · Package boundaries

| Unit | Input | Required result | Isolated check |
|---|---|---|---|
| Rust library in `crates/hub-core/` | A build or test request for `hub-core` alone | Builds without a display, webview, Tauri or frontend build | Run the core checks on a Rust-only runner after fetching locked dependencies |
| Svelte root in `src/` | Mount in an empty document without the desktop bridge | One visible main heading, “Hubby” | Mount, assert the accessible heading, unmount and mount again without duplicates |
| Tauri host in `src-tauri/` | Valid packaged assets and a launch request | One application window. Closing the last window ends the application | Run the host with local fixture assets in a Linux graphical session and observe window count and process exit |

The desktop package may depend on the core. The core cannot depend on the desktop package or Tauri, directly or transitively. The host owns the window and runtime. Svelte owns the rendered page. Neither starts polling or opens a user database in M01. No shared mutable state, test-only production command or placeholder Rust API is needed.

**Failure behaviour.** A missing frontend build must fail packaging before distribution. A window creation failure must produce a safe diagnostic and an unsuccessful exit. Do not retry indefinitely or leave a running application with no window. The host test may simulate a creation error at the launch boundary. Keep the real window check separate.

**Integration check.** Launch the actual packaged app on Kubuntu with networking disabled. Confirm the heading is visible, close the window and verify the application process exits. Record the platform and result. A packaging success alone cannot establish this behaviour.

## 01.2 · Build and verification

The verification workflow consumes a clean checkout, documented toolchain versions and committed lockfiles. It reports each failed check and returns an unsuccessful status if any required check fails. Dependency installation may use the network. The ordinary test suite must run offline twice from clean state after setup (C23).

| Check | Passing case | Negative control |
|---|---|---|
| Rust boundary | Run `cargo test --locked -p hub-core` and inspect the core dependency graph for desktop packages | Feed the boundary check a fixture graph containing an indirect dependency on Tauri. It must identify the offending path |
| Rust quality | Formatting, Clippy and workspace tests pass on a configured Linux runner | A deliberately failing assertion in a temporary checkout fails the test step |
| Frontend | Locked install, TypeScript checks, component tests and production build pass | Change the heading in a disposable copy. The component test must fail |
| Desktop | A clean Linux build produces a launchable application | Remove the built assets after the frontend build and run the packaging check without regenerating them. It must reject the missing assets |

Keep negative controls outside the normal passing source tree. Verify failure propagation once when introducing the workflow and again when changing its failure handling. A missing display is an environment limitation. Record the window check as pending until it runs on a suitable host.

## Handoff and completion

- **01.1** owns package manifests, workspace layout, shell, component test and local launch instructions. Core isolation and the Svelte component can proceed independently once paths are fixed.
- **01.2** owns verification scripts, CI and failure evidence. It can start when package names and commands are agreed. Final verification uses the integrated 01.1 checkout.
- **Authority** follows C24 and C26. Submit the production dependency list for owner approval before adoption. Agents may choose private helpers and test fixtures. Changes to package direction, permissions or production dependencies require review.
- **Done** means an independent reviewer can repeat the checks from a clean checkout, see the negative controls fail as intended and confirm the Kubuntu launch and exit. Report anything unverified.

M02 introduces typed application errors, settings and recovery. Later milestones own persistence, providers and scheduling. Design their module contracts when those milestones begin.
