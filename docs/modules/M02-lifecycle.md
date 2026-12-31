# M02 · Settings, diagnostics and profile lifecycle

A2 proposal for [02.1](../issues/02.1.md) and [02.2](../issues/02.2.md). Approve R1–R3 in the [register](../READINESS.md) by issue. [C01–C09 and C20–C26](../CONTRACTS.md) govern. These are behavioural signatures. Private representations remain local.

## 02.1 · Values and errors

Proposed core surface, with no runtime, serialization, OS, IDs for future records or persistence. Only export what callers use.

```rust
Preferences::default() -> Preferences
Preferences::validate(max_refreshes: i64) -> Result<Preferences, SettingsError>
Preferences::max_refreshes(&self) -> u8
Settings::new(initial: Preferences) -> Settings
Settings::snapshot(&self) -> Preferences
Settings::replace(&mut self, candidate: i64) -> Result<Preferences, SettingsError>
SettingsError::report(&self) -> Report
CorrelationId::next() -> CorrelationId
emit(operation: Operation, id: CorrelationId, elapsed: Duration, outcome: Outcome) -> ()
```

Settings is the sole writer for one in-memory session. Preferences has a private validated field, an owned immutable snapshot, equality by value and default 3 (C07). Propose inclusive 1–3 initially to demonstrate lowering without raising the default resource ceiling. Validate before narrowing. A valid replace returns the new snapshot, repeating it succeeds unchanged. Any invalid candidate leaves all prior snapshots and current value intact. Construction from a malformed stored value must fail validation, never silently default. Default only on fresh initialization. M03 adds durability before publication. No setting UI or interval here. No implicit settings globals, tasks, locks, I/O, cancellation or cleanup beyond drop.

Use thiserror for module errors. Preserve internal cause chains by ownership, expose only an owned Report with closed Code, Class and ordered permitted Action values. Safe context is the operation from a closed set (validateSettings, openProfile, preserveProfile, closeProfile). No string from external input, dynamic message or nested error crosses this boundary. Map by variant, never text. Only implement rows when exercised. No automatic retries.

| Code | Class | Allowed actions | Meaning |
|---|---|---|---|
| invalidPreference | invalidInput | correct | Reject candidate |
| cancelled | cancellation | none | Discard uncommitted work |
| busy | transient | retry | No admission, current state unchanged |
| invalidRequest | invalidInput | correct | Malformed command, stale revision or illegal transition |
| openFailed | recoveryRequired | retryOpen, restore, fresh, exit | Includes invalid persisted settings |
| preserveFailed | recoveryRequired | retryOpen, restore, fresh, exit | Original remains authoritative |
| closeFailed | permanent | exit | Finish cleanup and signal unsuccessful exit |

02.1 needs only invalidPreference plus the classification vocabulary. Use controlled synthetic module errors with private nested causes to test safe projection. Future timeout and XML codes belong to their modules. Users receive local text and controls selected by code and availability.

## 02.1 · Diagnostics

Outcome is Success or Failure(Code). Correlation IDs are unique for concurrent operations, independent of user input and reused only within one operation. Caller supplies operation, opaque non-personal correlation ID (process-local counter), elapsed Duration and outcome (success or Code) by value to a synchronous typed tracing emitter. Emit only operation, correlationId, elapsedMs and outcome as application fields. Use static event names. No Debug capture of arguments, causes or return objects, no arbitrary context map. Info for lifecycle success, warn for rejected edits or recoverable degradation, error for intervention, debug only by explicit opt-in with identical restrictions. No subscriber installation in the library. In 02.2 the host owns process filtering and output lifetime. Allow only Hubby events. Use bounded nonblocking admission to a host-owned stderr writer, drop on saturation, disable on sink failure and join on exit. No file sink. Delivery is best effort, no waiting for a consumer, never change the result on output failure.

Use scoped capture in tests, include private markers in input and nested errors, inspect fields and rendered messages at every enabled level including debug. Compare two operations for distinct IDs. Test absent subscriber and failing output. Verify the standalone core still builds. No new public diagnostic command.

## 02.2 · Profile and simulated store

Host creates one Profile on the desktop Tokio runtime and owns its completion through last-window close. Profile alone serializes transitions, owns Settings and one cancellable store operation. No shared writable snapshots. Use a single in-flight transition, reject overlapping requests as busy, keep snapshot reads and shutdown available. No unbounded backlog. Never block the event loop, hold a synchronous lock across await or spawn detached work. Observe errors including join failures as operation faults. In tests supply a controlled store with barriers and owned results. Production simulation starts empty and succeeds, without hidden fault switches.

Store boundary for this slice: async openOrCreate(cancel) returns validated preferences or fault, preserve(cancel) returns confirmation or fault, createFresh(cancel) returns preferences or fault only after preservation, close() settles accepted work and releases resources. Each call borrows the session store exclusively until completion. Cancellation wakes stalled test calls. A cancelled operation discards pending changes, a completed commit stands. A fake records call order and preserves original contents through failure. M03 substitutes the worker. No real paths, database, network, jobs or import in M02.

| State and input | Next state and effects |
|---|---|
| Launch or Recovery + retryOpen | Opening → Ready with settings, or Recovery with openFailed |
| Recovery + fresh without confirmation | Remain in Recovery, show confirmation locally. Cancel does nothing. Reject unconfirmed backend call |
| Recovery + confirmed fresh | Opening → preserve first. Failure → Recovery with preserveFailed and zero create calls. Otherwise createFresh → Ready or Recovery with openFailed and recoverable original |
| Recovery + restore | Show disabled with explanation until 11.2. No command or pretend success |
| Any live state + exit or window close | Closing → Closed. Reject new work, cancel and join pending operation, settle accepted writes, close once, then allow host exit. Repeated close joins same result |
| Other state/action pairs | Reject without store access |

Closing supersedes late Ready or Recovery publications. Resolve all waiters even on failure. If shutdown fails still drain owned tasks, emit safe closeFailed and return nonzero. Keep the M01 window creation path separate. Start profile work only after successful creation. No recovery loop on window failure.

## 02.2 · Desktop boundary

Proposed commands on the main local window only. Host translates Serde DTOs to core operations. TypeScript mirrors these shapes.

```ts
type Snapshot = {
  session: string, revision: string,
  state: 'opening' | 'ready' | 'recovery' | 'closing' | 'closed',
  error: Report | null
}
type Report = { code: Code, class: Class, operation: Operation, actions: Action[] }
type ResultDTO = { ok: Snapshot } | { error: Report }
profile_snapshot() => Promise<ResultDTO>
profile_action({session, revision, action: 'retryOpen' | 'fresh' | 'exit',
                confirmed: boolean}) => Promise<ResultDTO>
```

Use lower camel case operation names from the error section and literal strings from the tables, empty array for none. Session is opaque per profile lifetime, revision a monotonically increasing decimal string per transition (compare numerically). Fresh success rotates session. Require current tokens and exact fields, true only for fresh. Exit allowed from any live state, window close independent of tokens. Invalid input returns invalidRequest with the attempted operation (use openProfile for unreadable profile requests). Return the settled snapshot for accepted actions including recovery, acknowledge exit at Closing. Emit profileChanged with session and revision as an invalidation hint. Retrieve snapshot on mount, hint, re-entry and command completion. While Opening re-query with one outstanding read at a time on a bounded frequency timer so a lost completion event cannot strand the view. Stop timer and listeners on unmount or terminal state. Ignore superseded reads by local request sequence, accept session replacement only from a current authoritative read. Never render raw bridge exceptions. Show unavailable status and retry read on transport failure.

Keep one Hubby heading without a bridge. Show loading, ready (empty), recovery message with labelled actions and closing feedback, keyboard focus and textual confirmation. No test-only IPC. Verify wire success, rejected malformed/extra fields, stale tokens, reversed responses, dropped events, double retry, close during open and preserve, cleanup errors, remount and keyboard operation with fakes. Smoke the actual offline shell separately.
