# Hubby · V1 system architecture

Stage 3 · Proposed design for Kubuntu

The hub runs as one desktop application. It reads a local archive immediately and refreshes subscribed sources while open. Closing it ends all work. The core works without Tauri, a browser, a backend server or an account.

[Project-wide contracts](CONTRACTS.md) govern each boundary. Two owner decisions refine C08, C11, C16 and C22 for V1.

- After immediate retries are exhausted, keep the affected feed on a slower schedule. Show the failure and offer **Retry now**.
- A successful video URL copy or article launch marks that item seen. Users can mark it unseen again. This records a successful handoff, never proof of reading or watching.

## 1. Runtime collaboration

Arrows show requests. Results return to the caller. Progress events tell the UI when to query again.

```mermaid
flowchart TD
    UI["Svelte views"] --> Shell["Tauri commands"]
    Shell --> Library["Library and search"]
    Shell --> Sources["Subscriptions and categories"]
    Shell --> Jobs["Refresh scheduler"]
    Shell --> Profile["Profile lifecycle"]
    Jobs --> Sync["Refresh one source"]
    Sync --> Provider["YouTube or RSS/Atom"]
    Provider --> HTTP["Network policy"]
    Library --> DB["SQLite worker"]
    Sources --> DB
    Sync --> DB
    Profile --> DB
    Profile --> Jobs
    DB --> File["Local archive"]
```

The scheduler decides **when** to run. Sync coordinates **one** refresh. A provider interprets **one source**. Only the database worker commits changes. These boundaries let a new provider reuse scheduling, persistence and user feedback.

## 2. Code boundaries

Use a Cargo workspace with two Rust packages and a small Svelte application. Keep modules in the core package until they need independent distribution. The following paths are proposed, not generated.

| Path | Owns |
|---|---|
| `src/` | Svelte views, reusable controls, transient view state and a typed TypeScript client |
| `src-tauri/` | Desktop entry point, runtime wiring, Tauri permissions, command translation, OS paths, clipboard, browser and file dialogs |
| `crates/hub-core/src/domain/` | IDs, source and item types, validated values, deterministic identity and ordering rules |
| `crates/hub-core/src/app/` | Use cases, task ownership, error mapping and the narrow interfaces required from storage, providers and desktop actions |
| `crates/hub-core/src/providers/` | YouTube and generic RSS/Atom implementations with shared feed parsing |
| `crates/hub-core/src/network/` | HTTP destination checks, deadlines, request limits, response limits and retry policy |
| `crates/hub-core/src/storage/` | SQLite worker, queries, migrations and consistent snapshots |
| `crates/hub-core/tests/` | Cross-module workflows with controlled time, local feeds and temporary profiles |

The desktop entry point constructs the concrete services. The UI can request actions only through the typed client. Application code depends on domain types and the few interfaces it needs. Storage and providers implement those interfaces. Domain code cannot depend on Tauri, SQLite or network clients. No feature obtains a connection or a global service registry. Keep private helpers local.

## 3. Application modules

| Module | Independent responsibility | Collaborators and result |
|---|---|---|
| Profile | Start, recover, replace and stop one active profile | Starts storage and scheduler, owns cancellation and session identity |
| Settings | Validate preferences and publish committed changes | Storage persists portable values. Scheduler and thumbnails consume snapshots |
| Subscriptions | Add, remove, reactivate and categorise sources | Storage commits membership and source changes. Scheduler receives committed changes |
| Library | Query timelines, search retained items and change direct item categories, seen or saved state | Storage returns bounded pages, distinct counts and confirmed mutations |
| Item actions | Copy a video link or launch an article and record the result | Desktop performs the requested OS action. Library applies the seen transition |
| Scheduler | Coordinate triggers, capacity, delayed retries and cancellation | Reads active sources and dispatches sync jobs. Owns queued and running work |
| Sync | Fetch and commit one source, then return a typed outcome | Uses a provider and storage. Never controls the next run |
| Thumbnails | Serve visible cards from a bounded cache when enabled | Uses the network policy on cache misses. No effect on archive retention |
| Backup | Export or stage and validate one portable snapshot | Profile coordinates replacement. Storage owns snapshot consistency |

Expose operations such as refresh a source, search a page and set saved state. Do not expose SQL, arbitrary HTTP requests or general filesystem access through commands. Use explicit target states for user edits so retries cannot accidentally reverse them.

## 4. Refresh and recovery

1. Startup, a timer or a user request submits a source ID. Coalesce duplicate work and cap active feed refreshes at three by default. Delayed jobs occupy no active slot.
2. Sync reads the active source, subscription generation, profile session and prior HTTP validators. Select a provider by source type. YouTube accepts a channel ID. RSS/Atom accepts a feed URL.
3. The provider requests data through network policy and returns a batch of identified entries, unchanged status, partial results with diagnostics or a typed failure. Providers cannot mutate storage. Share parsing where practical. Keep YouTube video identity separate from its Atom transport.
4. Storage checks the session and subscription generation at commit. A removed source, restored profile or stale job invalidates the result. Upsert accepted metadata and refresh state atomically. Preserve first discovery and user flags. Never delete older entries because a feed window moved.
5. Advance validators only on complete ingestion. On partial ingestion retain valid entries, report skipped entries and allow reprocessing. An unchanged response updates the successful check time. Publish committed changes before the UI re-queries.
6. On failure retain history and last successful refresh. Record the safe error and next eligible attempt when storage is healthy. Do not let a failed source delay another source.

### Retry ownership

Network policy owns short, bounded retries for transient requests. The scheduler alone owns later attempts. After a failed run, increase the delay per source up to a cap. Respect a longer server-requested wait. Preserve the next eligible time across restarts without running while closed. Reset the failure streak after a successful check.

**Retry now** bypasses the app's slowdown, coalesces with active work and respects server restrictions. Display the earliest allowed time if deferred. Invalid input and blocked destinations require correction before another network attempt. A malformed remote feed can recover on a later scheduled check. Delays and timeouts are module policy values.

| Failure | User feedback | Recovery |
|---|---|---|
| Timeout after retry budget | “This feed timed out. Showing saved items.” Show last success and next attempt | Retry now or wait for the slower schedule |
| Partially usable feed | “Imported 12 items. Skipped 2 invalid entries.” | Keep accepted items and recheck later |
| Blocked destination | “This feed address is blocked.” | Edit the source. Never relax network policy automatically |
| Image unavailable | Placeholder on the affected card | Retry on a later eligible visible request |
| Database unavailable | Persistent recovery screen with safe explanation | Retry open, restore, preserve original and start fresh, or exit |
| Backup invalid | “This backup could not be restored. Your library is unchanged.” | Select another file after confirming the old state is intact |

Each error returns a stable code, safe context and permitted actions. Show source failures inline with a dashboard summary. Avoid repeated modal alerts. Internal diagnostics follow C01–C02. A database failure affects the profile and must never be treated as a collection of failed feeds.

## 5. Data and interaction boundaries

| Durable record | Rule |
|---|---|
| Source and refresh state | Retain source identity when polling stops. Track activity, generation, validators, failure streak and next eligible check separately from user preferences |
| Category membership | Flat categories have independent source and item assignments. Combine matches without duplicates. Removing a category never removes items |
| Item and source association | Match YouTube by video ID and generic entries by source-scoped stable identity. Keep historical associations for retained sources |
| User state | Seen and saved belong to the local item. Neither flag is overwritten during import |
| Preferences | Persist portable settings with the profile. Resolve local paths through the desktop shell |

Search and timeline queries share source, category, content type and state filters. Return distinct items in stable pages. Query retained history locally even offline. The frontend keeps the current query, selection and pending states. Discard old results after a query or session change. Reconcile on view entry and after successful commands even if an event is lost.

**Unsubscribe.** Ask whether to keep history, delete it or cancel. Explain the effect on saved items. Commit the choice and invalidate older jobs together. Cancel network work after commit. Reusing the same channel ID must never revive an old job.

**Copy or open.** Resolve the selected item in the active profile and validate its URL. Only a successful clipboard write or OS browser handoff triggers a seen update. On failure preserve the original flag. If the external action succeeds but persistence fails, say “Link copied, but the item could not be marked seen” or the equivalent for an article. Retry only the state change. A later manual change takes precedence over an older completion. Never repeat an external action automatically.

## 6. Profile lifecycle

- **Start.** Open or create the store through the worker, verify schema and migration status, load the local view, then schedule eligible sources. An existing unreadable store enters recovery. No automatic replacement.
- **Export.** Take a consistent snapshot through the worker and write one portable file to the selected destination. Warn about unencrypted history. Exclude logs and replaceable caches.
- **Restore.** Validate in isolation before asking for replacement confirmation. Stop admission, quiesce jobs and writes, preserve the current store and invalidate the session. Switch to the staged store, reopen and verify before resuming. Recover the prior store if switching fails. An interrupted replacement must be resolved on startup before jobs run.
- **Exit.** Stop timers and new work, cancel network requests, settle accepted writes, close the worker and join owned tasks. Leave no background service.

## 7. Architecture review

| Boundary | Evidence required before accepting implementation | Contracts |
|---|---|---|
| Core and shell | Exercise use cases without a webview. Verify typed errors, redaction, settings and stable ordering | C01–C05, C20–C22 |
| Scheduling | Fake clock and controlled feeds prove isolation, limits, slower retries, restart handling and cancellation | C06–C09, C16 |
| Persistence | Replay feeds during edits, unsubscribe and restore. Verify no lost flags, duplicate items or stale writes | C10–C15 |
| External data | Test invalid feeds, blocked redirects, invisible thumbnails and offline browsing | C16–C19 |
| Delivery | Trace tests to acceptance criteria, review dependencies and keep implementation inside approved boundaries | C23–C26 |

The team can defer exact Rust signatures, SQL schema, numeric budgets, backup container format and frontend styling until the relevant module designs. A future YouTube API integration must revisit identity, credentials and retention policy before using the same provider interface.
