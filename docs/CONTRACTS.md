# Hubby · V1 engineering contracts

Stage 2 · Design baseline for review

Use these contracts when designing interfaces, assigning issues and reviewing changes. Each issue should name the relevant contract IDs and turn their verification examples into acceptance tests or review checks. M01 establishes the foundation. Verify application guarantees issue by issue.

## Decisions and scope

The owner selected the following seven policies. Changes require owner approval.

| Decision | Policy | Contract |
|---|---|---|
| D01 | One dedicated worker owns the live SQLite connection | C10 |
| D02 | Fetch thumbnails on visibility, cache locally and provide an off switch | C19 |
| D03 | Portable backups are unencrypted in V1 | C15 |
| D04 | Enter recovery mode if the database cannot open | C09 |
| D05 | Use standard platform application directories | C03 |
| D06 | Approve every new production dependency before adoption | C24 |
| D07 | Release the project's own code under MIT | C24 |

The following contracts apply the agreed product scope and delegated engineering defaults. The final section identifies provisional choices. Module specifications will define exact signatures, schemas and limits. If two contracts conflict, report the smallest reproducing scenario and seek a decision before implementing the disputed behaviour.

## Core conventions

### C01 · Error handling

Fallible Rust operations return typed results. Use module errors with thiserror, preserve causes internally and map them to stable application codes at boundaries. Distinguish invalid input, cancellation, transient failure, permanent failure and recovery-required faults. Never use display text for control flow. Production panics require a documented internal invariant. External inputs and unavailable resources must never trigger one.

**Verify** — A timeout and invalid XML yield different codes. Neither terminates the application or exposes raw diagnostics to the UI.

### C02 · Diagnostics

Use structured tracing with operation, opaque correlation ID, elapsed time and outcome. Log lifecycle milestones at info, recoverable degradation at warn and failed operations requiring intervention at error. Debug output is opt-in. Exclude browsing history, titles, search text, URLs, credentials, feed bodies, backup contents and sensitive paths at every level. Sanitize nested causes. Logging failures must never block recovery.

**Verify** — Inject a unique marker into a URL, query and nested error. Capture all levels and confirm the marker is absent.

### C03 · Configuration and paths

Rust validates typed preferences and supplies documented defaults. Reject invalid edits without changing prior values. Report malformed persisted settings and preserve the original for recovery. Use standard per-user data, configuration and cache locations on Kubuntu and equivalent locations on future platforms. Only explicit import and export use user-selected paths. Restores resolve machine-specific paths anew.

**Verify** — Reject zero concurrency, restart and observe the last valid value. Restore under a different home directory.

### C04 · Ownership and lifetime

Rust owns committed application state. SQLite holds durable records. The scheduler owns job lifetimes and the UI owns transient view state. Give every mutable resource one responsible owner and an explicit shutdown path. Pass values or snapshots across boundaries. Avoid global mutable state. A refresh may update provider fields only.

**Verify** — Save an item during a delayed refresh. After refresh and restart the bookmark survives alongside the updated title.

### C05 · Shared values

Use distinct Rust types for source, category and item IDs. Keep local IDs stable across refresh and restore. Represent missing metadata explicitly. Store known instants in UTC and localise only for display. Keep publication and first discovery separate. Sort newest first using discovery time when publication is unknown, with a stable ID tie-breaker. Label fallback dates accurately.

**Verify** — Equal timestamps and missing dates give repeatable ordering across restarts. A timezone change preserves the underlying instant.

## Execution

### C06 · Async execution

Use the desktop application's Tokio runtime for async work. Keep synchronous database operations on the database worker. Bound other blocking work and keep it off the UI and async executor threads. Every spawned task has an owner that observes completion or failure. The Rust core must be exercisable without a webview.

**Verify** — With a stalled feed and a delayed database request, UI navigation and cancellation remain responsive. A failed task reaches its owner.

### C07 · Concurrency

Default to three simultaneous feed refreshes across all triggers. This counts active operations independently of OS thread count. Enforce finite queues and bounded image work. On saturation, coalesce duplicates or report capacity. Lowering a limit delays new starts until capacity returns. Never hold a synchronous lock across an await or remote request.

**Verify** — Block ten feeds at a controlled server. Observe at most three active refreshes and lower the limit to one while three are running.

### C08 · Job management

Coalesce startup, manual and periodic requests for the same source into one queued or running refresh. Every admitted job ends once as succeeded, failed or cancelled. Cancellation is cooperative. Stop retries and discard uncommitted results when cancellation wins. If commit wins, report the committed outcome. Reject late writes from removed subscriptions or superseded database sessions.

**Verify** — Trigger all three refresh paths together, then unsubscribe and re-add the same channel before the old response arrives. That response cannot populate the new subscription.

### C09 · Startup, recovery and exit

On first use create a fresh store. Otherwise open and validate the existing store, complete migrations, display local data and start refresh. A failed open or migration enters recovery with retry, restore, explicit fresh start and exit. Disable normal writes and refresh in recovery. Preserve the existing store before a confirmed fresh start. If preservation fails, stop and explain why.

On exit stop scheduling, cancel outstanding requests, resolve accepted writes, close storage and join owned work. No tray process, service or refresh continues after exit.

**Verify** — Start with an unreadable database and confirm no automatic replacement. Close during a stalled refresh and reopen with committed data intact.

## Persistence

### C10 · Database access

One dedicated worker owns the live rusqlite connection. Other components submit bounded requests and receive owned results or typed errors. No live handles or borrowed rows escape. Parameterise queries, page large reads and keep network waits outside transactions. Worker failure resolves waiting callers with an error and disables further writes pending recovery.

**Verify** — Interleave paged search with a save. Simulate worker failure and check that queued callers finish without hanging.

### C11 · Integrity and user state

Commit related changes atomically. A source may belong to many categories. Duplicate membership is forbidden. Removing a category removes its memberships only. Direct item assignments and inherited subscription assignments coexist. Count each matching item once and preserve direct assignments across source edits. Successful URL copy or browser handoff marks an item seen. Failed handoff preserves its flag. Seen and saved flags are independent and manually reversible. Unsaving preserves history. Derive counts from distinct items matching the view. Report write success only after commit.

**Verify** — Put a source into two categories. A combined view counts its item once. Interrupt category removal midway and verify full rollback.

### C12 · Identity and updates

Match YouTube entries by video ID and feed entries by stable source-scoped Atom ID or RSS GUID. For missing IDs use a validated stable link scoped to the source. Where no reliable key exists, skip with a diagnostic. Never merge by title alone. Repeated imports update metadata in place, preserving local identity, first discovery and user state. Distinct feeds may legitimately carry the same article.

**Verify** — Import a renamed item twice and an unrelated item with the same title. Expect two records and unchanged flags on the first.

### C13 · Retention and deletion

Keep discovered metadata and links indefinitely by default. Local search covers retained history, including items absent from later feeds. Unsubscribing offers keep history, delete history or cancel. Explain the impact on saved items before destructive confirmation. Keeping history stops polling and preserves search and bookmarks. Deletion removes only the selected source's data and preserves shared records still in use. Cache eviction never deletes history.

**Verify** — Run each unsubscribe path on the same fixture, restart offline and compare subscriptions, search results and saved items.

### C14 · Schema migration

Track ordered versions. Refuse unsupported newer stores without writing. Preserve a recoverable original before upgrading. Validate the upgraded store before normal use. Failed or interrupted upgrades must leave a usable previous version or enter recovery with the original intact. Never silently reset a schema.

**Verify** — Upgrade every supported fixture, reopen twice and compare records. Inject a mid-upgrade fault and try a future schema.

### C15 · Portable backup and restore

Export one versioned, unencrypted file to a chosen destination. Warn that anyone with access can read subscriptions and history. Capture a consistent snapshot of sources, categories, memberships, items, links, user flags and portable preferences. Exclude thumbnails, logs, credentials and temporary files. Publish only a complete export. Protect an existing destination from failed replacement.

Restore offline into staging. Validate format, supported versions, bounded sizes, structure, integrity and record relationships before changing live state. Reject unsafe paths and unexpected executable content. Preview the impact and require confirmation before replacement. Pause jobs and writes, preserve the current store, switch to the validated state and reload views. On failure retain or recover the prior state. If interrupted, resolve the switch before normal startup. In recovery mode preserve unreadable originals without requiring a successful logical export.

**Verify** — Round-trip a populated profile offline. Try a truncated file, an unsupported version, insufficient disk space and interruption during replacement. Verify the original remains recoverable and a delayed pre-restore job cannot write into restored data.

## External interaction

### C16 · Networking

Route feed and thumbnail requests through a shared reqwest policy. Bound connect time, total elapsed time including retries, redirects and decoded response size. Retry only transient failures of safe reads with capped exponential backoff and jitter. Respect Retry-After or defer the request if it exceeds the budget. Stop on cancellation. After exhausted retries, schedule slower per-source attempts and offer Retry now subject to server restrictions. Use available ETag or Last-Modified validators. Advance validators only with successful ingestion. A 304 preserves items.

**Verify** — Simulate a timeout, 429, 404, malformed body and 304. Confirm bounded attempts, no retry for permanent errors and no validator advancement after failed ingestion.

### C17 · External data

Treat feed content as untrusted. Parse RSS and Atom with feed-rs under explicit input and resource limits. Forbid external entity resolution. Render feed text safely without executing markup. Missing optional fields remain unknown. Skip isolated invalid entries with a count. Reject unusable documents without replacing cached content or marking the refresh fully successful.

**Verify** — Use fixtures with missing dates, unsafe markup, an invalid link, oversized content and broken XML. Good entries survive isolated faults. No embedded resource loads automatically.

### C18 · Provider behaviour

V1 accepts YouTube channel IDs through public Atom feeds and RSS/Atom feed URLs. Providers return source identity, entry identities, available metadata, links and diagnostics. They cannot change user state, write directly to storage or schedule jobs. Report partial success separately from complete failure. Missing entries imply no deletion. Search covers observed entries only. Never assume a fixed feed length or promise complete channel history.

YouTube actions copy the video URL. Articles open externally on explicit request. Exclude scraping, playback, media downloads, OAuth, the Data API and Shorts classification from V1. Review provider permissions and retention terms before distribution or adding a new integration.

**Verify** — Replay overlapping feed windows of different sizes. Previously discovered entries remain searchable, duplicates stay absent and one unavailable source leaves others usable.

### C19 · Privacy and trust boundaries

Keep personal state local. No telemetry or application account. Allow only validated public HTTP(S) feed, image and article destinations. Reject embedded credentials, non-public network targets and unsafe schemes. Recheck redirects and actual connection destinations. Keep certificate verification enabled. Limit Tauri permissions to required actions. Never expose arbitrary shell, filesystem or network access.

Start thumbnail requests only for visible items when enabled. Use a bounded local cache. Explain that image hosts receive requests. Disabling images stops new requests and cancels outstanding downloads. A missing image must leave the item usable.

**Verify** — Block a redirect to a private address and a script URL. Measure zero image requests for hidden cards or disabled thumbnails. Revisit a cached card without a second fetch while fresh.

## Desktop interface

### C20 · Commands and events

Expose narrow typed Tauri commands with Serde payloads and TypeScript counterparts. Validate all inputs in Rust. Return a result or a stable error code with safe context. Use events for progress and change notifications. Never rely on event delivery as proof of a committed mutation. Scope long-running operation updates to their job and current profile session.

**Verify** — Send an invalid ID directly to a command. Confirm rejection without mutation. Check representative success and error payloads against the frontend contract.

### C21 · View consistency

Load authoritative snapshots on initial display and after restore. Reconcile after changes and on view re-entry. Discard stale responses after a filter, query or profile changes. Preserve active filters when refreshing. Roll back speculative UI state on failed writes. All views must agree on seen and saved state after reconciliation.

**Verify** — Reverse two search responses, drop an update event and fail a save. Only the current search appears and re-entering the view shows committed flags.

### C22 · Feedback and accessibility

Distinguish first load, empty results, refresh in progress, partial failure, offline cached data and recovery. Keep usable content visible during refresh. Show affected sources, latest successful refresh when known and appropriate retry actions. Make essential actions keyboard accessible with visible focus. Use text or accessible labels alongside colour. Confirm clipboard success only when copying succeeds.

**Verify** — Navigate by keyboard with one failed source. Retry it independently and simulate denied clipboard access. No false success or loss of cached content occurs.

## Development and review

### C23 · Verification

Derive tests from guarantees before implementing behaviour. Use controlled clocks, fixtures, isolated temporary databases and local test servers with test-only routing. Keep live provider checks separate and opt-in. Cover normal, boundary, failure and relevant race cases. For every failure distinguish a defect, incorrect test, ambiguous requirement, environment issue or provider failure. Preserve evidence and never relax an assertion merely to obtain a pass.

**Verify** — Run the ordinary suite offline twice from clean state. Review the issue's contract IDs against tests and identify any unverified guarantee.

### C24 · Dependencies and licensing

The project's own code uses MIT. Include the MIT licence and correct copyright details before release. Track third-party licences and notices separately. Owner approval is required before adding any new production dependency in Rust or the frontend. List direct additions and newly introduced transitive packages in the approval request, with purpose, alternatives, maintenance, licensing and release impact. A suggested library is not blanket approval of its dependency graph. Commit application lockfiles and flag unexpected changes for review.

**Verify** — Compare manifests, resolved production dependencies and lockfiles to the approved baseline. Account for additions, approval records and required notices before merge.

### C25 · Code quality

Keep the Rust core independent of Tauri. Document public behaviour, ownership, errors and cancellation. Require formatting, Clippy, Rust tests, TypeScript checks, frontend tests and a reproducible Linux build in CI as components land. Use locked dependencies. No new unsafe Rust without prior review and explicit owner approval. Do not silently disable checks.

**Verify** — Run applicable checks from a clean checkout. Record toolchain versions, command results, skipped checks and reasons in the review.

### C26 · Implementation authority

| Level | Authority |
|---|---|
| A0 | The owner controls product direction, acceptance and releases. |
| A1 | Agents investigate technology and architecture and recommend options. |
| A2 | Agents propose public interfaces, schemas and security boundaries for approval. |
| A3 | Agents implement agreed modules and scoped refactors within their contracts. |
| A4 | Agents choose private helpers, fixtures, test mechanics and documentation details independently. |

Apply A3 and A4 only within the assigned scope. Stop the affected change for conflicting requirements, new production dependencies, unsafe code, changed observable behaviour, public interfaces, ownership, concurrency, privacy, security, architecture or storage formats beyond approval. Report the affected contract, alternatives, recommendation and reversal cost. Continue independent work. Require independent review before acceptance.

**Verify** — In review, trace each public change to approval and each claimed guarantee to evidence. A private helper rename may proceed independently. A new database column outside the approved migration requires escalation.

## Provisional choices for module design

These proposals do not establish release requirements. Resolve each before assigning the affected implementation. Record accepted changes against the relevant contract IDs.

| Topic | Working proposal | Decision point |
|---|---|---|
| Refresh cadence | Configurable 30-minute interval while open, plus startup and manual refresh | C07–C09 scheduler design |
| Seen status | Start newly discovered items unseen. Subsequent transitions follow C11 | C11 and C22 interaction design |
| Network and storage limits | Set numerical deadlines, retry counts, queue sizes, parser limits and thumbnail cache budget against fixtures | C07 and C16–C19 |
| Backup packaging | Versioned manifest and SQLite snapshot in one archive. Start with manual export. Scheduled rotation remains optional. | C14–C15 |
| Performance | Exercise 200 sources and 100,000 items on a documented Kubuntu machine before setting latency budgets | C10 and C23 |

See [architecture](ARCHITECTURE.md) for component owners, dependency direction and data flow. Leave exact Rust traits, database tables, wire formats and algorithm choices to the relevant module contracts.
