# Post-M01 audit and decision register

**READY WITH APPROVALS** for M02. M01 complete per owner. See [module graph](modules/V1.md), [M02 proposal](modules/M02-lifecycle.md), [coverage](TRACEABILITY.md), [workflow](WORKFLOW.md) and [GitHub drafts](issues/GITHUB.md). No separate ADR files found. D01–D07, both architecture refinements and roadmap scope decisions remain controlling.

## RESOLVED findings

- C25. Two Rust 2024 packages. The core contains only a doc comment, no API or tests. Host depends only on Tauri and tauri-build, no core edge until 02.2. No jobs, commands, store or providers yet. Architecture §2 describes planned paths. Cargo.lock has 375 entries, npm 136 records including root. Svelte is the sole direct production npm package.
- 01.1–01.2. Host creates one window, masks launch errors and tests returned creation failure. Vite assets match build.rs. Svelte tests remount without IPC. Read-only Ubuntu CI populates caches then runs scripts/verify offline. Its all-target tree guard catches Tauri and hubby. Review internal core imports manually. Separate negative controls exercise HEAD. CI alone cannot prove two clean runs or graphical exit.
- README pointed at 01.1, Contracts had pre-M01 status and Contributing linked missing PUBLISH.md. Navigation updated. Empty core graph is historical after R2. Keep desktop isolation and heading/launch controls.
- C11/C18 sequencing. Implement guarded seen writes with article launch in 05.2, reuse for copy in 06.2, add reversal and precedence tests in 10.1. Likewise 03.3 defines removal, 05.2 exposes it and 07.1 attaches cancellation.

## Outstanding decisions

BLOCKER prevents the named change. Address IMPORTANT before the affected milestone. DEFERRED needs later evidence. Record owner, date and accepted scope against each issue. All proposals remain A2.

| Gate | Affected work | Consequence, recommendation and trade-off | Approval |
|---|---|---|---|
| R1 BLOCKER | M02 02.1 Settings, diagnostics | C03/C07 lack upper bound. Approve M02 value, error and tracing surfaces and 1–3 to limit resource use at cost of tuning | Owner |
| R2 BLOCKER | M02 02.1 core | Approve exact C24 batch below. Custom errors depart from C01 and bespoke logging adds privacy review | Owner |
| R3 BLOCKER | M02 02.2 Profile, host, client | C09 restore depends on 11.2. Approve disabled restore until then, simulated lifecycle, cancellation and scoped IPC in M02. Avoid false success at cost of staged recovery. Resolve dependency batch below | Owner |
| R4 IMPORTANT | M03 and 04.1 Domain, Library, Subscriptions, providers | Incompatible keys lose history. Agree ID representation, UTC precision, tie direction, link normalization, shared associations, initial unseen and additive categories before parallel work. Derived joins cost reads but avoid stale membership | Owner |
| R5 BLOCKER | M03 storage, Profile | Concurrent instances or failed migration risk loss. Approve schema, bounded worker, process exclusion and crash preservation before 03.1. Reject second writer at cost of simultaneous use | Owner |
| R6 BLOCKER | M04–M07 Sync, providers, network, actions | Agree outcomes before 04.1 and commit race before 04.2. Approve peer enforcement, limits and parser policy before M05. Reject unverifiable targets even at compatibility cost. Define browser handoff boundary since subsequent OS navigation is outside app control | Owner |
| R7 IMPORTANT | M07 Scheduler, Settings | Restart could bypass server delays. Approve proposed configurable 30 minutes, caps, partial scheduling and clock-change rules. Longer waits reduce load and freshness | Owner |
| R8 IMPORTANT | M08–M10 views, Library, images | Approve page invalidation, filter semantics, image default and eviction budgets before respective slices. Restart changed pages to avoid duplicates at cost of selection movement | Owner |
| R9 BLOCKER | M11 Backup, Profile, storage | Approve manifest plus snapshot, size limits and crash-safe staging before export. Temporary space buys rollback on failed replacement | Owner |
| R10 DEFERRED | M12 qualification | Avoid arbitrary budgets. Measure proposed 200 sources and 100,000 items on documented hardware before thresholds | No for measurement, owner for thresholds |
| R11 IMPORTANT | M12 providers and distribution | Unresolved terms block release. Review permissions, retention, attribution and notices before packaging even if this delays distribution | Owner |
| R12 BLOCKER | All milestones, new production edges and public surfaces | Prevent unauthorized graph, trust or schema changes. Review per slice before adoption. More reviews simplify rollback | Owner C24/C26 |

### Dependency evidence

R2 disposable offline resolution from M01. Direct core additions thiserror 2.0.28 (typed derives) and tracing 0.1.45 (std only, defaults off). Newly reachable via thiserror are thiserror-impl 2.0.28, proc-macro2 1.0.113, quote 1.0.47, syn 3.0.14 and unicode-ident 1.0.27. Via tracing are pin-project-lite 0.2.19 and tracing-core 0.1.37. Workspace package delta zero, lock diff only hub-core edges. Local metadata lists tracing and tracing-core MIT, others MIT OR Apache-2.0 with additional Unicode-3.0 for unicode-ident. Preserve notices. Reuse locked versions to reduce update burden. Review macro build exposure and feature drift with host lock updates. No external maintenance assessment claimed.

R3 disposable resolution over R2. Host adds local hub-core 0.1.0, serde 1.0.230 with derive for DTOs, tokio 1.55.1 with sync and rt on the existing runtime, tracing 0.1.45 std only for a host-owned filtered subscriber. No new Cargo packages. Compared with M01 Linux host tree, only hub-core, tracing and transitive tracing-core 0.1.37 newly reachable. Frontend adds @tauri-apps/api 2.13.0 for typed invocation and events, one new npm lock entry and zero transitive additions. Serde and JS API offer MIT or Apache-2.0, Tokio and tracing MIT. Track notices and keep JS API aligned with Tauri 2. Prefer explicit bindings over global injection, shared runtime over a second executor and a small field allowlist over general log formatting. Maintaining the subscriber requires redaction and shutdown tests. Confirm actual lock and feature diffs against these disposable results before adoption. Repeat C24 for rusqlite, reqwest, feed-rs and OS or archive integrations at first use.
