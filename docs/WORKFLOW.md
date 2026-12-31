# Single-issue workflow

## Implementation prompt

Implement only Hubby issue XX.X. Read AGENTS.md and applicable local instructions, README, PROJECT, the assigned docs/issues/XX.X.md and milestone, ROADMAP, ARCHITECTURE, CONTRACTS, referenced module specifications, READINESS and the matching TRACEABILITY rows. Inspect status, implementation, tests, manifests, locks and CI before editing. Preserve existing work. Confirm prerequisite evidence and distinguish integration gates from start gates.

Apply C26 exactly. Use A1 for investigation and A2 for proposals. Verify recorded owner decisions and C24 direct plus resolved transitive approval before adoption. Escalate unresolved contract conflicts or out-of-scope behaviour, dependencies, public surfaces, security, privacy, ownership, concurrency, storage or unsafe code with IDs, options, recommendation and reversal cost. Pause affected changes and continue independent work. Never infer approval from a roadmap or library name.

Derive observable checks first, including relevant boundaries, injected failures and races. Implement only approved A3 work. Use A4 for private helpers, documentation, fixtures and tests. Preserve approved interfaces, assertions and M01 isolation. Run the verification protocol and inspect the resulting diff including untracked files. Report changed files, requirement-to-test evidence, limitations and handoff for independent review. No publication or acceptance.

## Verification protocol

From repository root after README setup, use the applicable commands. Run the integrated verifier in disposable checkouts of the proposed tree with populated caches and separate empty targets twice under C23. It reinstalls frontend packages. Keep live providers opt-in.

```sh
cargo fmt --all --check
cargo test --locked -p hub-core
cargo tree --locked -p hub-core --edges all
cargo clippy --locked -p hub-core --all-targets -- -D warnings
npm run check
npm test
npm run build
cargo test --locked --workspace
scripts/verify
git diff --check
```

When changing verifier failure handling run scripts/negative-controls against a committed disposable candidate. Verify each failure reason. For UI changes record real Kubuntu offline launch, one heading, keyboard, relevant scenario, close and process exit separately. Use isolated temporary profiles, fake time, barriers and controlled test-only network routing. Preserve sanitized failure evidence. Classify failures per C23. Never weaken a test. Record revision, tools, platform, commands, results, skips and reasons, CI status, approval references and remaining risks.

## Independent review prompt

Independently review Hubby XX.X against the original issue, AGENTS.md, PROJECT, ROADMAP, ARCHITECTURE, CONTRACTS, module specification and recorded decisions. Read those before the implementation summary. Compare the full candidate against its base including locks, fixtures and removed assertions. Trace each acceptance statement and affected contract to code and an executable check or manual record. Check for scope drift, missing approvals, inappropriate dependencies, privacy leaks, state loss and unowned tasks. Reproduce the verification protocol independently, challenge at least one failure boundary and inspect cleanup. Report findings by severity with file, location, contract ID, reproduction, expected versus actual and residual risk. Identify unverified guarantees even if CI passes. Recommend readiness or changes. Leave acceptance and release to the owner.
