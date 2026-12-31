# V1 · GitHub drafts

Use headings as titles after specifications land on main. Check existing roadmap IDs first. Labels are suggestions. Dependencies use local IDs. No publication authorized.

## M02 · Start, report errors and exit

A rejected preference leaves the old value intact. Logs omit a seeded private URL. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M02.md) · Milestone M02 · Labels milestone, lifecycle · External prerequisites 01.2.

- [ ] 02.1 · Typed errors, redacted diagnostics and validated preferences
- [ ] 02.2 · Startup, recovery and exit states using a simulated store

**Acceptance** — A failed open shows recovery actions. Closing stops pending work. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M02 / 02.1] Typed errors, redacted diagnostics and validated preferences

Make invalid edits and private failures safe before startup. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/02.1.md) · Milestone M02 · Labels implementation, lifecycle · Depends on 01.2.

- [ ] Implement the M02 core value and report API, typed tracing emitter, approved manifest edges and lock delta.
- [ ] Check default 3, replace with 1 then 2 twice, retain the first snapshot. Reject i64 extremes, -1, 0 and 4 without narrowing or mutation.

**Acceptance** — A rejected preference leaves the old value intact. Logs omit a seeded private URL. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M02 / 02.2] Startup, recovery and exit states using a simulated store

Prove recovery and shutdown before real data is at risk. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/02.2.md) · Milestone M02 · Labels implementation, lifecycle · Depends on 02.1.

- [ ] Wire host to core, scoped diagnostics, simulated store, M02 transitions, typed commands and accessible Svelte states.
- [ ] Drive open failure then retry, fresh refusal and preservation failure. Race double retry and close against stalled open and preserve. Assert zero leaked tasks and one close even on fault.

**Acceptance** — A failed open shows recovery actions. Closing stops pending work. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M03 · Persist a local library

An interrupted migration preserves the original. An unsupported newer database opens in recovery. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M03.md) · Milestone M03 · Labels milestone, storage · External prerequisites 02.2.

- [ ] 03.1 · Dedicated SQLite worker, versioned schema and recovery
- [ ] 03.2 · Source, item, user state and both category relationships
- [ ] 03.3 · Keep, delete or cancel on unsubscribe

**Acceptance** — Keep preserves search and direct assignments. Delete warns about saved data. Cancel leaves all records unchanged. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M03 / 03.1] Dedicated SQLite worker, versioned schema and recovery

Open local state safely before admitting writes. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/03.1.md) · Milestone M03 · Labels implementation, storage · Depends on 02.2.

- [ ] Replace simulation with one bounded worker, standard app paths, approved versioned schema and durable settings adapter.
- [ ] Create, reopen twice and upgrade each supported fixture. Reject future schema without writes, malformed settings without reset and second writer without damage.

**Acceptance** — An interrupted migration preserves the original. An unsupported newer database opens in recovery. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M03 / 03.2] Source, item, user state and both category relationships

Give imports and edits stable independent identities. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/03.2.md) · Milestone M03 · Labels implementation, storage · Depends on 03.1.

- [ ] Implement typed IDs, UTC ordering, source and item associations, transactional upsert, flags, both category joins and bounded retained reads.
- [ ] Replay renamed and equal-title items across sources with equal and missing dates. Assert stable IDs, first discovery, independent flags and one distinct inherited plus direct match.

**Acceptance** — Insert a fixture twice, restart and verify stable IDs, preserved flags and a single result per category. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M03 / 03.3] Keep, delete or cancel on unsubscribe

Make retention a deliberate choice. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/03.3.md) · Milestone M03 · Labels implementation, storage · Depends on 03.2.

- [ ] Expose removal impact with saved count and confirmed keep/delete/cancel operations plus generation invalidation and reactivation.
- [ ] Try all branches including no saved items, shared items and stale confirmation after a new save. Reconfirm changed impact before destructive commit.

**Acceptance** — Keep preserves search and direct assignments. Delete warns about saved data. Cancel leaves all records unchanged. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M04 · Prove the provider boundary

A test adapter returns identified items, unchanged, partial and failed outcomes without access to SQLite or the scheduler. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M04.md) · Milestone M04 · Labels milestone, providers · External prerequisites 02.2 03.3.

- [ ] 04.1 · Review the FeedProvider contract, registration and common item representation
- [ ] 04.2 · Refresh one source into the archive

**Acceptance** — Replay overlapping windows. A renamed entry updates in place, older entries remain searchable and a removed source rejects late results. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M04 / 04.1] Review the FeedProvider contract, registration and common item representation

Prove a built-in adapter can extend existing content types. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/04.1.md) · Milestone M04 · Labels implementation, providers · Depends on 02.2.

- [ ] Agree common keys with 03.2, define FeedProvider request and result and register the controlled test-only article adapter.
- [ ] Exercise complete, unchanged, partial and failed windows with its own source identifier. Reject missing reliable key and retain diagnostic counts.

**Acceptance** — A test adapter returns identified items, unchanged, partial and failed outcomes without access to SQLite or the scheduler. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M04 / 04.2] Refresh one source into the archive

Import one window without corrupting history. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/04.2.md) · Milestone M04 · Labels implementation, providers · Depends on 03.3 04.1.

- [ ] Coordinate active session and generation read, provider call and guarded atomic metadata plus refresh-state commit.
- [ ] Exercise 304, partial, unusable and repeated windows. Only complete ingestion advances validators. Preserve flags and last success on failure.

**Acceptance** — Replay overlapping windows. A renamed entry updates in place, older entries remain searchable and a removed source rejects late results. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M05 · Follow a news feed end to end

Test deadlines, blocked destinations, redirects, rate limits and conditional refresh without public network access. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M05.md) · Milestone M05 · Labels milestone, feeds · External prerequisites 04.2.

- [ ] 05.1 · Shared network policy and controlled HTTP test server
- [ ] 05.2 · RSS/Atom provider and minimal subscription screen

**Acceptance** — Add a feed, refresh, see a headline, open its article and find it after an offline restart. A malformed entry leaves valid items usable. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M05 / 05.1] Shared network policy and controlled HTTP test server

Make external reads bounded and destination-safe. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/05.1.md) · Milestone M05 · Labels implementation, feeds · Depends on 04.2.

- [ ] Expose validated feed and image reads with validators, deadlines, cancellation and transient retry budget. Supply test-only routing.
- [ ] Reject credentials, unsafe schemes, private redirect, changed DNS peer and bad certificate. Test exact and over-limit decoded bytes and redirects.

**Acceptance** — Test deadlines, blocked destinations, redirects, rate limits and conditional refresh without public network access. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M05 / 05.2] RSS/Atom provider and minimal subscription screen

Deliver the first offline-readable article. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/05.2.md) · Milestone M05 · Labels implementation, feeds · Depends on 05.1.

- [ ] Add bounded shared parsing, feed URL input, manual single refresh via Sync, retained list, removal choices and guarded article launch through narrow IPC.
- [ ] Test RSS and Atom IDs, link fallback, missing metadata, invalid entry, external entities, excessive input, unsafe markup and broken XML. No active content or unsolicited fetch.

**Acceptance** — Add a feed, refresh, see a headline, open its article and find it after an offline restart. A malformed entry leaves valid items usable. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M06 · Follow YouTube channels

Two overlapping feed windows retain all observed videos once. No account or API key is requested. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M06.md) · Milestone M06 · Labels milestone, youtube · External prerequisites 05.1 05.2.

- [ ] 06.1 · Public Atom adapter and channel ID input
- [ ] 06.2 · Video cards and copy action

**Acceptance** — Clipboard receives the selected URL. Denied access displays a safe error. No playback or media download starts. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M06 / 06.1] Public Atom adapter and channel ID input

Collect public videos without credentials. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/06.1.md) · Milestone M06 · Labels implementation, youtube · Depends on 05.1. Integrate with 05.2 before acceptance.

- [ ] Register channel ID to public Atom adapter using shared parsing and typed subscription input. Coordinate shared screen with 05.2.
- [ ] Reject invalid channel ID before HTTP. Replay variable overlapping windows, duplicate video IDs, absent dates and malformed entries.

**Acceptance** — Two overlapping feed windows retain all observed videos once. No account or API key is requested. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M06 / 06.2] Video cards and copy action

Let users take a video link elsewhere. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/06.2.md) · Milestone M06 · Labels implementation, youtube · Depends on 06.1 05.2.

- [ ] Resolve video by session and ID, reuse guarded action, implement clipboard adapter and labelled card feedback.
- [ ] Check wrong type, stale ID, invalid URL and denied clipboard. No seen write or success feedback on denial.

**Acceptance** — Clipboard receives the selected URL. Denied access displays a safe error. No playback or media download starts. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M07 · Keep feeds current while open

Three refreshes run at most by default. Overlapping triggers coalesce. Closing leaves no workers running. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M07.md) · Milestone M07 · Labels milestone, scheduler · External prerequisites 05.1 and 05.2 for integration.

- [ ] 07.1 · Startup, manual and periodic scheduling with cancellation
- [ ] 07.2 · Slower retries, source status and Retry now

**Acceptance** — A failing source retains its history while another updates. Manual retry honours server limits. Success resets the delay. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M07 / 07.1] Startup, manual and periodic scheduling with cancellation

Refresh active sources fairly while open. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/07.1.md) · Milestone M07 · Labels implementation, scheduler · Depends on 05.1. Integrate with 05.2 before acceptance.

- [ ] Own bounded queue, triggers, job completion, committed interval and capacity updates, unsubscribe cancellation and shutdown. Route manual requests through Scheduler when integrated.
- [ ] Use fake time and ten stalled sources. Coalesce three triggers, test saturation and lower three to one without starting another until capacity returns.

**Acceptance** — Three refreshes run at most by default. Overlapping triggers coalesce. Closing leaves no workers running. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M07 / 07.2] Slower retries, source status and Retry now

Keep healthy sources moving during repeated failures. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/07.2.md) · Milestone M07 · Labels implementation, scheduler · Depends on 07.1.

- [ ] Persist per-source streak and eligibility through worker, expose validated cadence and capacity controls, status and Retry now.
- [ ] Advance fake clock through capped slowdown, restart, server wait and success reset. Invalid settings preserve previous values. Block invalid destinations pending correction.

**Acceptance** — A failing source retains its history while another updates. Manual retry honours server limits. Success resets the delay. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M08 · Browse one dashboard

Stable chronological pages survive missing dates, offline startup and out-of-order responses. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M08.md) · Milestone M08 · Labels milestone, dashboard · External prerequisites 05.2 06.2 07.2.

- [ ] 08.1 · Combined, video, article and source views
- [ ] 08.2 · Visible-only thumbnails and keyboard navigation

**Acceptance** — Hidden cards make no image requests. Disabling images stops fetching. A broken image leaves controls usable. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M08 / 08.1] Combined, video, article and source views

Read across sources independently of refresh. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/08.1.md) · Milestone M08 · Labels implementation, dashboard · Depends on 05.2 06.2 07.2.

- [ ] Expose bounded home, article, video and per-source snapshots with filters, selection and source failure summary.
- [ ] Exercise equal timestamps, unknown date label, timezone change, missing image and page boundary with no duplicate ID.

**Acceptance** — Stable chronological pages survive missing dates, offline startup and out-of-order responses. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M08 / 08.2] Visible-only thumbnails and keyboard navigation

Make remote images optional and bounded. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/08.2.md) · Milestone M08 · Labels implementation, dashboard · Depends on 08.1.

- [ ] Add visibility requests, private local cache with eviction, host disclosure, persisted off switch and keyboard navigation.
- [ ] Count zero hidden or disabled requests, one fresh cache hit without fetch, bounded concurrent misses and safe invalid image placeholder.

**Acceptance** — Hidden cards make no image requests. Disabling images stops fetching. A broken image leaves controls usable. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M09 · Organise and search

One category contains a channel and a blog. Renaming or deleting it preserves all content. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M09.md) · Milestone M09 · Labels milestone, library · External prerequisites 08.1.

- [ ] 09.1 · Flat category management and subscription assignments
- [ ] 09.2 · Direct item assignments and membership labels
- [ ] 09.3 · Local search and combined filters

**Acceptance** — Search one channel offline, then search a category spanning providers. A refresh preserves manually assigned items. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M09 / 09.1] Flat category management and subscription assignments

Organise subscriptions across providers. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/09.1.md) · Milestone M09 · Labels implementation, library · Depends on 08.1.

- [ ] Expose flat category create, rename, delete and explicit source membership through confirmed commands.
- [ ] Assign channel and blog, repeat assignment, reject unknown target and invalid name under approved rules.

**Acceptance** — One category contains a channel and a blog. Renaming or deleting it preserves all content. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M09 / 09.2] Direct item assignments and membership labels

Explain each category match. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/09.2.md) · Milestone M09 · Labels implementation, library · Depends on 09.1.

- [ ] Expose direct item membership edits and direct/inherited reasons with distinct counts.
- [ ] Exercise both removal orders in Roadmap Rust and Networking scenario, including duplicate direct assignment.

**Acceptance** — Pass the Rust and Networking scenario in ROADMAP.md, including both removal orders and distinct counts. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M09 / 09.3] Local search and combined filters

Find retained items offline. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/09.3.md) · Milestone M09 · Labels implementation, library · Depends on 09.2.

- [ ] Add parameterised paged local text and source, category, type and status filters over distinct results.
- [ ] Exercise empty query, quotes, no matches, combined predicates and last-page boundary including a vanished feed entry.

**Acceptance** — Search one channel offline, then search a category spanning providers. A refresh preserves manually assigned items. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M10 · Track seen and saved items

Successful copy or browser handoff clears unseen. Failure preserves it. A failed state write never repeats the external action. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M10.md) · Milestone M10 · Labels milestone, state · External prerequisites 08.1 and 09.3 for counts.

- [ ] 10.1 · Seen and unseen actions
- [ ] 10.2 · Bookmarks, unseen counts and reversible edits

**Acceptance** — Unsaving preserves history. A saved unseen item survives refresh and appears once in a matching category. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M10 / 10.1] Seen and unseen actions

Make seen state reversible across views. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/10.1.md) · Milestone M10 · Labels implementation, state · Depends on 08.1.

- [ ] Expose explicit seen targets, reconcile views and complete manual precedence and failed persistence retry controls.
- [ ] Repeat same target and change manually before delayed handoff completion. Late completion must preserve later intent and saved bit.

**Acceptance** — Successful copy or browser handoff clears unseen. Failure preserves it. A failed state write never repeats the external action. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M10 / 10.2] Bookmarks, unseen counts and reversible edits

Retain selected items independently of seen state. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/10.2.md) · Milestone M10 · Labels implementation, state · Depends on 10.1. Integrate with 09.3 before acceptance.

- [ ] Expose saved targets, bookmark view and distinct unseen counts using common filters.
- [ ] Save unseen twice, refresh, unsave and confirm history remains. Reject stale session and roll back failed optimistic edit.

**Acceptance** — Unsaving preserves history. A saved unseen item survives refresh and appears once in a matching category. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M11 · Back up and recover

Snapshot during a write contains a consistent profile, including direct assignments, without thumbnail cache or logs. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M11.md) · Milestone M11 · Labels milestone, backup · External prerequisites 03.3 07.2 09.3 10.2.

- [ ] 11.1 · Single-file unencrypted export with privacy warning
- [ ] 11.2 · Offline restore, preview, confirmation and rollback

**Acceptance** — Restore to a fresh profile. Invalid or interrupted replacement preserves the original. Late jobs cannot change restored content. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M11 / 11.1] Single-file unencrypted export with privacy warning

Export a portable consistent profile. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/11.1.md) · Milestone M11 · Labels implementation, backup · Depends on 03.3.

- [ ] Warn before chosen destination, request worker snapshot, write approved versioned unencrypted file and publish only when complete.
- [ ] Cancel dialog and interrupt export with disk full. Compare prior destination bytes and verify staging cleanup.

**Acceptance** — Snapshot during a write contains a consistent profile, including direct assignments, without thumbnail cache or logs. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M11 / 11.2] Offline restore, preview, confirmation and rollback

Recover without trusting imported files. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/11.2.md) · Milestone M11 · Labels implementation, backup · Depends on 11.1 07.2 09.3 10.2.

- [ ] Stage offline, bound and validate, preview, confirm, quiesce, preserve, switch session and reload. Enable recovery restore.
- [ ] Reject truncated, future, oversized, traversal, executable and orphan fixtures. Cancel preview, exhaust disk and interrupt each switch phase. Verify recoverable original.

**Acceptance** — Restore to a fresh profile. Invalid or interrupted replacement preserves the original. Late jobs cannot change restored content. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## M12 · Qualify the Kubuntu release

Run the test-only platform scenario, recovery cases and offline workflow. Record responsiveness and resource use on documented hardware. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/M12.md) · Milestone M12 · Labels milestone, release · External prerequisites 08.2 11.2.

- [ ] 12.1 · Provider extension rehearsal and reliability review
- [ ] 12.2 · Package, document and review V1

**Acceptance** — Install on clean Kubuntu, test backup portability, verify MIT and third-party notices, review distribution terms and obtain owner release approval. **Done** when all linked scenarios and failure controls pass together with independent review and owner acceptance.

## [M12 / 12.1] Provider extension rehearsal and reliability review

Prove extension and reliability on integrated code. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/12.1.md) · Milestone M12 · Labels implementation, release · Depends on 08.2 11.2.

- [ ] Run test provider through scheduling, storage, search, categories, bookmarks and restore. Record hardware, dataset, latency, memory and shutdown evidence.
- [ ] Repeat isolated contract fixtures including redaction, worker death, capacity, migration interruption and delayed stale commits.

**Acceptance** — Run the test-only platform scenario, recovery cases and offline workflow. Record responsiveness and resource use on documented hardware. **Done** after integration evidence, locked checks, independent review and owner acceptance.

## [M12 / 12.2] Package, document and review V1

Prepare a reviewable Kubuntu candidate. [Specification](https://github.com/CatNamedSpots/Hubby/blob/main/docs/issues/12.2.md) · Milestone M12 · Labels implementation, release · Depends on 12.1.

- [ ] Produce local installable candidate, workflow guide, limitations, privacy warnings, dependency inventory, MIT and third-party notice review.
- [ ] Check package contents against approved locks and licences. Flag missing notice or unresolved provider permission as release blocker.

**Acceptance** — Install on clean Kubuntu, test backup portability, verify MIT and third-party notices, review distribution terms and obtain owner release approval. **Done** after integration evidence, locked checks, independent review and owner acceptance.
