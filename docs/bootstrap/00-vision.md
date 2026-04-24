# Vision

This monorepo exists to reduce development workflow pain by turning software intent into explicit, connected artifacts.

The long-term goal is to help engineers and agents work from the same source of truth instead of reconstructing intent from code diffs, memory, and scattered chat history.

## Problem

Modern development has several recurring failures:

- context lives in people's heads
- code review is overloaded as a proxy for product validation
- acceptance criteria are often vague prose, not executable artifacts
- test suites prove fragments of behavior but do not explain intent clearly
- legacy systems accumulate fear because nobody can answer blast-radius questions with confidence
- AI agents can generate code quickly but often drift away from the intended behavior

## Product thesis

The system should make it easy to move from:

> "I don't know what will break if I merge this change"

into:

> "This change affects these specs, invalidates these assumptions, and requires rerunning these acceptance criteria. Here is the evidence."

That requires a traceability spine, not just a test runner.

## Core shift

The product shifts development culture from:

- reading code diffs as the primary review artifact

into:

- reading spec diffs
- executing acceptance criteria as plans
- reviewing evidence and behavior visually
- linking changes back to explicit intent

Code still matters, but code should stop being the only place where intent can be reconstructed.

## Canonical artifact chain

The core chain for the MVP is:

`Spec -> AcceptanceCriterion -> Plan -> Run -> Evidence -> ReviewDecision -> Commit`

This chain should allow the system to answer:

- Why does this feature exist?
- What behavior is expected?
- How do we verify it?
- What happened when we ran it?
- What did a human approve?
- Which commits implemented or modified it?

## What success looks like

An engineer should be able to:

1. Draft a product spec for a feature.
2. Turn the spec into explicit acceptance criteria.
3. Turn each AC into an executable plan.
4. Run that plan against a browser app or CLI runtime.
5. Observe evidence, object state changes, and final assertions.
6. Approve or reject the result with far less cognitive load than reading raw code diffs.
7. Later, use links between code and specs to estimate blast radius when the code changes.

## Long-term direction

The eventual system may include:

- browser and CLI runtimes
- agent-assisted plan generation
- agent-assisted patch suggestions
- code intelligence and blast radius analysis via file links and SCIP
- legacy-project decomposition into smaller product specs and technical specs

But the durable value is not “AI writes code”.

The durable value is:

> turning software intent, execution, evidence, and review into one connected artifact system.
