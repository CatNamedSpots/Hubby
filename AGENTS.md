# Working in Hubby

Read README.md and docs/PROJECT.md for product scope, docs/CONTRACTS.md for shared rules, docs/ARCHITECTURE.md for ownership and docs/ROADMAP.md for sequencing. Read the relevant docs/modules/ contract and issue before editing. Follow the owner's explicit decisions. Report contradictions with the affected IDs and continue independent work.

- Give each module one responsibility. Specify inputs, outputs, side effects, resource ownership, failure handling and an isolated test. Design the next module just before implementing it.
- Work on the assigned issue only. Use A2 for interface proposals, A3 for implementation inside approved boundaries and A4 for routine helpers, documentation and tests. The owner controls acceptance and release.
- Apply C24 before adopting new production dependencies. Present the direct list and resolved transitive changes together for review. Never interpret a proposed technology as approval of its full dependency graph.
- Escalate changes to public behaviour, privacy, security, persistence, concurrency, ownership or unsafe code. Choose routine reversible details independently.
- Preserve user work. Keep secrets, databases, personal feeds, local paths and generated artefacts out of Git. Do not publish, push, create remote issues or modify remotes without authorisation.
- Verify independently against acceptance criteria. Use deterministic fixtures. Do not weaken assertions. Report what passed, what failed and what was not run. Keep review and release decisions with the owner.
