# Hubby · V1 roadmap

Stage 4 · Proposed delivery sequence

**Release goal.** On Kubuntu, a user can follow YouTube channels and RSS/Atom feeds, organise individual items alongside entire subscriptions, search retained history offline and restore the archive on another installation.

Use [ARCHITECTURE.md](ARCHITECTURE.md) for ownership and [CONTRACTS.md](CONTRACTS.md) for engineering guarantees. This roadmap supplies the delivery order and acceptance scenarios. M01 is complete. M02–M12 are proposals. See the [audit and decision gates](READINESS.md), [module graph](modules/V1.md), [traceability matrix](TRACEABILITY.md) and [GitHub drafts](issues/GITHUB.md).

## Scope decisions

| Owner decision | V1 commitment | Deferred |
|---|---|---|
| Platform integration | Built-in Rust providers registered at build time | Runtime plugins, additional public platforms and the YouTube Data API |
| Organisation | Flat user-defined categories shared across platforms | Nested categories |
| Membership | Many categories per subscription and per individual item | Automatic assignment rules |

### How categories work

Use additive membership as the proposed default. An item appears in a category when its source belongs there or the user assigned the item directly. Keep the two reasons separate. Derive inherited membership when reading the library so changing a source also updates its historical items. Count each matching item once.

For example, assign a programming channel to **Rust** and one of its videos to **Networking**. That video now appears in both categories. Assigning it directly to **Rust** as well must leave the Rust count unchanged. Removing the channel from Rust leaves that one video there. Removing a direct assignment while its source still qualifies leaves it visible with an “Inherited from channel” label. V1 has no per-item exclusion rule.

C11 and the architecture cover direct item assignments. The subscriptions module owns category definitions and source assignments. The library owns direct item assignments and combined queries. Storage enforces uniqueness and removes both kinds of membership atomically when deleting a category. Include both in C15 backups. No module may store inherited membership as an independent user choice.

### How to prove another platform fits

In M04, add a test-only built-in provider that emits ordinary article records from controlled fixtures. It uses its own source identifier and can report partial success. Register it through the same path as production providers. Keep it out of release builds.

Repeat this test in M12 through scheduling, storage, search, categories, bookmarks and restore. Review the diff. Adding a provider for an existing content type should need only its adapter, registration, input configuration and tests. Provider-specific branches in shared scheduling, retry policy, database queries or category logic fail this check. New content types, authentication or platform-specific retention policies may require separate design work.

## Milestones and issue candidates

Each numbered row is a proposed GitHub issue. The acceptance column defines the smallest useful demonstration. Unless specified, the second issue uses the first. Milestone numbers are for tracking. Prerequisites determine what can proceed in parallel.

### M01 · Launch a desktop shell

[M01 specification](issues/M01.md)

No prerequisites. C23–C26.

| ID | Deliverable | Acceptance |
|---|---|---|
| [01.1](issues/01.1.md) | Rust workspace, isolated core and Tauri/Svelte shell | Launch on Kubuntu and run core tests without a webview |
| [01.2](issues/01.2.md) | Locked builds and CI checks | A clean checkout builds. A deliberately failing fixture blocks the check |

### M02 · Start, report errors and exit

[M02 specification](issues/M02.md)

Requires M01. C01–C06, C09, C20–C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [02.1](issues/02.1.md) | Typed errors, redacted diagnostics and validated preferences | A rejected preference leaves the old value intact. Logs omit a seeded private URL |
| [02.2](issues/02.2.md) | Startup, recovery and exit states using a simulated store | A failed open shows recovery actions. Closing stops pending work |

### M03 · Persist a local library

[M03 specification](issues/M03.md)

Requires M02 and the category clarification above. C04–C05, C10–C14.

| ID | Deliverable | Acceptance |
|---|---|---|
| [03.1](issues/03.1.md) | Dedicated SQLite worker, versioned schema and recovery | An interrupted migration preserves the original. An unsupported newer database opens in recovery |
| [03.2](issues/03.2.md) | Source, item, user state and both category relationships | Insert a fixture twice, restart and verify stable IDs, preserved flags and a single result per category |
| [03.3](issues/03.3.md) | Keep, delete or cancel on unsubscribe | Keep preserves search and direct assignments. Delete warns about saved data. Cancel leaves all records unchanged |

### M04 · Prove the provider boundary

[M04 specification](issues/M04.md)

Requires M02 for 04.1 and M03 for 04.2. C05, C12, C16–C18.

| ID | Deliverable | Acceptance |
|---|---|---|
| [04.1](issues/04.1.md) | Review the FeedProvider contract, registration and common item representation | A test adapter returns identified items, unchanged, partial and failed outcomes without access to SQLite or the scheduler |
| [04.2](issues/04.2.md) | Refresh one source into the archive | Replay overlapping windows. A renamed entry updates in place, older entries remain searchable and a removed source rejects late results |

### M05 · Follow a news feed end to end

[M05 specification](issues/M05.md)

Requires M04. C16–C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [05.1](issues/05.1.md) | Shared network policy and controlled HTTP test server | Test deadlines, blocked destinations, redirects, rate limits and conditional refresh without public network access |
| [05.2](issues/05.2.md) | RSS/Atom provider and minimal subscription screen | Add a feed, refresh, see a headline, open its article and find it after an offline restart. A malformed entry leaves valid items usable |

This is the first usable reader. Build only the interface needed for this workflow here.

### M06 · Follow YouTube channels

[M06 specification](issues/M06.md)

Requires 04.2 and 05.1. C12, C17–C20.

| ID | Deliverable | Acceptance |
|---|---|---|
| [06.1](issues/06.1.md) | Public Atom adapter and channel ID input | Two overlapping feed windows retain all observed videos once. No account or API key is requested |
| [06.2](issues/06.2.md) | Video cards and copy action | Clipboard receives the selected URL. Denied access displays a safe error. No playback or media download starts |

### M07 · Keep feeds current while open

[M07 specification](issues/M07.md)

Requires 04.2 and 05.1. C06–C09, C16, C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [07.1](issues/07.1.md) | Startup, manual and periodic scheduling with cancellation | Three refreshes run at most by default. Overlapping triggers coalesce. Closing leaves no workers running |
| [07.2](issues/07.2.md) | Slower retries, source status and Retry now | A failing source retains its history while another updates. Manual retry honours server limits. Success resets the delay |

### M08 · Browse one dashboard

[M08 specification](issues/M08.md)

Requires M05, M06 and M07. C05, C19–C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [08.1](issues/08.1.md) | Combined, video, article and source views | Stable chronological pages survive missing dates, offline startup and out-of-order responses |
| [08.2](issues/08.2.md) | Visible-only thumbnails and keyboard navigation | Hidden cards make no image requests. Disabling images stops fetching. A broken image leaves controls usable |

### M09 · Organise and search

[M09 specification](issues/M09.md)

Requires 03.2 and 08.1. C11–C13, C21–C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [09.1](issues/09.1.md) | Flat category management and subscription assignments | One category contains a channel and a blog. Renaming or deleting it preserves all content |
| [09.2](issues/09.2.md) | Direct item assignments and membership labels | Pass the Rust and Networking scenario above, including both removal orders and distinct counts |
| [09.3](issues/09.3.md) | Local search and combined filters | Search one channel offline, then search a category spanning providers. A refresh preserves manually assigned items |

### M10 · Track seen and saved items

[M10 specification](issues/M10.md)

Requires 08.1. Integrate with M09 for category counts. C04, C11, C20–C22.

| ID | Deliverable | Acceptance |
|---|---|---|
| [10.1](issues/10.1.md) | Seen and unseen actions | Successful copy or browser handoff clears unseen. Failure preserves it. A failed state write never repeats the external action |
| [10.2](issues/10.2.md) | Bookmarks, unseen counts and reversible edits | Unsaving preserves history. A saved unseen item survives refresh and appears once in a matching category |

### M11 · Back up and recover

[M11 specification](issues/M11.md)

Requires M03 for export and M07 for coordinated restore. Validate the complete profile after M09 and M10. C09–C15, C19.

| ID | Deliverable | Acceptance |
|---|---|---|
| [11.1](issues/11.1.md) | Single-file unencrypted export with privacy warning | Snapshot during a write contains a consistent profile, including direct assignments, without thumbnail cache or logs |
| [11.2](issues/11.2.md) | Offline restore, preview, confirmation and rollback | Restore to a fresh profile. Invalid or interrupted replacement preserves the original. Late jobs cannot change restored content |

### M12 · Qualify the Kubuntu release

[M12 specification](issues/M12.md)

Requires M01–M11. C01–C26.

| ID | Deliverable | Acceptance |
|---|---|---|
| [12.1](issues/12.1.md) | Provider extension rehearsal and reliability review | Run the test-only platform scenario, recovery cases and offline workflow. Record responsiveness and resource use on documented hardware |
| [12.2](issues/12.2.md) | Package, document and review V1 | Install on clean Kubuntu, test backup portability, verify MIT and third-party notices, review distribution terms and obtain owner release approval |

## Delegation and review

- After M02, develop storage and the provider contract together once shared identity types are approved.
- After 04.2 and 05.1, the YouTube adapter and scheduler can proceed independently using controlled fixtures. Assign the shared subscription screen to one owner.
- After 08.1, category and user-state work can proceed in parallel against agreed query and mutation interfaces. Integrate counts before accepting either workflow as complete.
- Before assigning any issue, write its module contract, identify dependencies and exclusions, and define observable failures. Use A2 for interfaces and schema changes, A3 for implementation and A4 for routine helpers and tests. Apply C24 to every new production dependency.
- Close an issue only after its acceptance scenario passes, negative cases are tested and an independent reviewer checks the diff. Keep live provider checks separate. Record unresolved product decisions instead of silently changing behaviour.

## Assignment order

Begin with [02.1](issues/02.1.md) after R1 and R2, then 02.2 after R3. Apply R12 throughout. The following arrows mean prerequisite → dependent. Dotted arrows are integration gates. Complete a milestone only after its integrated scenarios pass.

```mermaid
flowchart LR
  A[01.2] --> B[02.1] --> C[02.2]
  C --> D[03.1] --> E[03.2] --> F[03.3]
  C --> G[04.1] --> H[04.2]
  F --> H
  H --> I[05.1] --> J[05.2]
  I --> K[06.1] --> L[06.2]
  J -.-> K
  J --> L
  I --> M[07.1] --> N[07.2]
  J -.-> M
  J --> O[08.1]
  L --> O
  N --> O
  O --> P[08.2]
  O --> Q[09.1] --> R[09.2] --> S[09.3]
  O --> T[10.1] --> U[10.2]
  S -.-> U
  F --> V[11.1] --> W[11.2]
  N --> W
  S --> W
  U --> W
  W --> X[12.1]
  P --> X
  X --> Y[12.2]
```

03.2 owns durable mapping, 04.1 provider representation. Agree common domain keys first. 05.2 owns shared parsing and subscription UI integration. Use fixtures for 06.1 and 07.1 until available. 11.1 can use a populated schema fixture after 03.3. Recheck the full preference set including images before qualifying restore in M12. No cycle requires a placeholder service.
