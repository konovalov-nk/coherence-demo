# Decision log

This file records architectural and product decisions for the monorepo.

The goal is not to capture every thought. The goal is to preserve the reasoning behind decisions that would otherwise be lost in chat history.

## How to use this file

Each entry should be short and explicit.

Recommended format:

- ID
- Date
- Status
- Decision
- Context
- Consequences

## Entry template

### DEC-XXXX: title

- Date:
- Status: proposed | accepted | superseded | rejected
- Decision:
- Context:
- Consequences:

---

## Initial decisions

### DEC-0001: Rust is the source of truth for the artifact system

- Date: 2026-04-16
- Status: accepted
- Decision: Core domain models, orchestration, persistence, evidence normalization, review models, and code intelligence live in Rust.
- Context: The monorepo needs a durable strongly-typed core that can support multiple runtimes and long-lived tooling.
- Consequences: Browser automation may still use another ecosystem when that is the practical choice, but Rust remains authoritative.

### DEC-0002: Browser execution uses a TypeScript Playwright worker

- Date: 2026-04-16
- Status: accepted
- Decision: Browser automation is executed in a dedicated TypeScript worker using Playwright, with Rust communicating through a defined protocol.
- Context: Browser automation ergonomics and ecosystem support are strongest in TypeScript/Node.
- Consequences: Browser execution is split from the core runtime orchestrator, which stays in Rust.

### DEC-0003: The first proof is one closed artifact loop, not full architecture completeness

- Date: 2026-04-16
- Status: accepted
- Decision: The first milestone is `Spec -> AC -> Plan -> Run -> Evidence -> ReviewDecision` for the URL shortener scenario.
- Context: The system is broad and can easily drift into architecture astronautics without proving user value.
- Consequences: Packages and features that do not support this loop should be postponed.

### DEC-0004: Manual file links come before SCIP

- Date: 2026-04-16
- Status: accepted
- Decision: Initial blast-radius support will use explicit human-maintained file links from specs/ACs to code.
- Context: SCIP-based precision is useful but should not block proving the workflow.
- Consequences: Early blast-radius will be coarse but good enough to validate the concept.

### DEC-0005: Replay is important but not mandatory for every run

- Date: 2026-04-16
- Status: accepted
- Decision: The system should support human playback/review, but replay should not be mandatory on every successful run.
- Context: Full visual review on every AC will become a new bottleneck.
- Consequences: The product needs a trust ladder and evidence-first review flow later.
