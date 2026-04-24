# Step 1. Gathering requirements.

1. I read a document called `requirements.md`
2. `requirements.md` contain the following:

```plaintext
URL shortener.
Create an application that allows user to store original URLs and receive short version of it.
When you open short link, it must redirect to original.
```
3. I start thinking what would be Spec for those requirements.

There are two options:
- We already have existing application (e.g. mobile, web, desktop)
- This is a greenfield project

Right now we focus on making a project from scratch.
First, we need `spec` artifact that would translate "ambiguous" requirements into deterministic criteria.

From erd.md we have Spec shape:

- title
- description
- level
- status

And we need to translate our requirements to minimal spec that captures intent of the requirements while
being as explicit as possible, detailing what is missing from original doc, "compressing" it down to
something we can implement.

- "application" can mean a lot of things. We want web app.
- "Store original URLs" -> "Save URLs into DB table after submitting POST /urls/new { original: "http://example.com" }"
- "Receive short version of it" -> "URL is stored in DB as { id, original, short, created_at }, and POST /urls/new endpoint returns { short: "http://localhost:3000/As7FeZ9q" }"
- "When you open short link, it must redirect to original." -> "After entering http://localhost:3000/As7FeZ9q into web browser address bar, server responds with HTTP 302 -> http://example.com"

This is where human engineer makes effort to translate messy world requirements into business domain: web pages, browsers, links, databases, and so on.

With that in mind, spec of this level (product, highest level) should not be very detailed, as the main point is to capture intent that could be easily shared across non-technical stakeholders. Designer and Product do not operate on HTTP status codes, but they absolutely care about UX/UI, error/success messages, and how the flow looks like from high level, which is "when we operate from user perspective".

Since product spec should stay readable by humans, I keep low-level HTTP/database mechanics mostly in Acceptance Criteria and executable Plans, while the top-level product spec captures user-visible intent and expected flow.

4. So I'm gonna create this spec file manually from CLI, because we have nothing yet:

```bash
spec create \
  --title="Create and use short URLs" \
  --slug="urls/create-and-use" \
  --level="product" \
  --status="draft"

# -> { id: "PRODUCT-1", created_at: "2026-04-18T01:34:27Z", title: "Create and use short URLs", slug: "urls/create-and-use", level: "product", status: "draft" }
```

This creates sqlite3 record in the table `specs`.

I want to add following description:

```plaintext
# Goal
User wants to store an external HTTP/HTTPS URL under a short link they can share easily.

This covers:

- create short URL
- see success/error UX
- open short URL and get redirected
- open nonexistent short URL and get not-found

These ACs are mostly user-visible.

# Scenarios
- User opens the web page, fills a URL, presses "Shorten", and receives a generated short URL.
- User opens an existing short URL in a browser and is redirected to the stored destination.
- User submits invalid input and sees a clear validation error without creating a record.
- User opens a non-existing short URL and sees a not-found page.

# Validation rules
- Only absolute external HTTP/HTTPS URLs are accepted.
- URLs whose host matches the application host are rejected.
- URLs must be syntactically valid under the application's URL parsing rules.
- URLs exceeding product-defined length limits are rejected.

# Constraints / invariants
- Creating a short URL stores the submitted destination as application data.
- Redirecting a short URL returns exactly one redirect response to the stored destination.
- The application does not recursively resolve downstream redirects during normal redirect handling.

# Non-goals
- No auth
- No analytics
- No custom aliases
- No expiration
- No guarantee that external destinations remain reachable, safe, or non-recursive after creation
- No remote availability / malware / redirect-chain scanning in MVP
```

I can do this with:

```bash
spec describe PRODUCT-1
# -> default text editor opens i.e. micro, nano, vi, etc
# -> description is loaded into it
# -> after I put the text and exit, it is saved
```

or:

```bash
spec describe PRODUCT-1 --file="/tmp/product-1-spec-description.md"
```

5. Now, you probably noticed that our product spec is a bit tough to reason about:
   - Scenarios
   - Validation rules
   - Constraints
   - What we explicitly won't do

And you're right to question what exactly should stay on spec, and what should go to acceptance criterions.
Here's the idea that I would suggest adopting for now, as a convention.

## Spec levels

### Product

- User-visible behavior
- Business intent
- UX expectations
- Policies visible at the edge

### Technical

- Internal architecture decisions
- Module boundaries
- Validation rules
- Data flow
- Algorithmic behavior
- Contracts between components

### Infra

- Storage/indexing
- Runtime limits
- Deployment constraints
- Retries/timeouts
- Browser/runtime/platform quirks
- Low-level operational invariants

---

Here's example for our URL shortener app.

> URL validation policy**

Yes — separate technical spec.

> “show success message after create”

No — that’s still product level.

> “reject same-host URL to avoid self-shortening”

Could live in product AC at first, but once validation policy gets richer, move it under technical spec.

---

5. Let's create three technical specs and link them to product.

The purpose of this split is to isolate decisions that:
- can drift independently
- own specific files/modules later
- deserve their own ACs
- might be validated with cheaper plans than browser E2E

Pretty much Separation of concerns from SOLID.

So our initial shape becomes:

- `PRODUCT-1` — Create and use short URLs
  - `TECH-1` — URL validation policy
  - `TECH-2` — Redirect resolution semantics
  - `TECH-3` — Short-code persistence and uniqueness

Now let's create them.

```bash
spec create \
  --title="URL validation policy" \
  --slug="urls/validation-policy" \
  --level="technical" \
  --status="draft"

# -> { id: "TECH-1", ... }

spec create \
  --title="Redirect resolution semantics" \
  --slug="urls/redirect-resolution" \
  --level="technical" \
  --status="draft"

# -> { id: "TECH-2", ... }

spec create \
  --title="Short-code persistence and uniqueness" \
  --slug="urls/persistence-and-uniqueness" \
  --level="technical" \
  --status="draft"

# -> { id: "TECH-3", ... }
```

Now we link them back to product:

```bash
spec link PRODUCT-1 TECH-1 --relation="decomposes_to"
spec link PRODUCT-1 TECH-2 --relation="decomposes_to"
spec link PRODUCT-1 TECH-3 --relation="decomposes_to"
```

Our artifact graph now looks like:

- `PRODUCT-1`
  - `TECH-1`
  - `TECH-2`
  - `TECH-3`

This means our spec UI / visualizer can show:
- parent product intent
- child technical decisions
- which ACs belong to which layer
- what exactly changed when we edit implementation details later

Now let's simplify `PRODUCT-1`, because some of its contents clearly belong to technical level.

For example:
- "Only absolute external HTTP/HTTPS URLs are accepted" -> `TECH-1`
- "URLs whose host matches the application host are rejected" -> `TECH-1`
- "Redirecting a short URL returns exactly one redirect response" -> `TECH-2`
- "Application does not recursively resolve downstream redirects" -> `TECH-2`

These are still important, but product spec should stay readable in under 2 minutes.

So we update `PRODUCT-1` description to something like:

```plaintext
# Goal
User wants to store an external URL under a short link they can share easily.

# Scenarios
- User opens the web page, fills a URL, presses "Shorten", and receives a generated short URL.
- User opens an existing short URL in a browser and is redirected to the stored destination.
- User submits invalid input and sees a clear validation error without creating a record.
- User opens a non-existing short URL and sees a not-found page.

# Technical specs

See attached spec artifacts.
(later this section can be simply displayed via UI/CLI tooling)

- TECH-1: URL validation policy
- TECH-2: Redirect resolution semantics
- TECH-3: Short-code persistence and uniqueness

# Non-goals
- No auth
- No analytics
- No custom aliases
- No expiration
- No remote availability / malware / redirect-chain scanning in MVP
```

And then we describe technical specs separately.

---

## TECH-1: URL validation policy

```bash
spec describe TECH-1
```

```plaintext
# Goal
Define which submitted URLs are accepted by the system.

# Covers
- accepted schemes
- external-only rule
- same-host rejection
- parsing rules
- length limit
- normalization policy, if any

# Notes
This spec exists because validation rules can evolve independently from top-level product wording.
```

Now we can create ACs for it:

```bash
spec ac create TECH-1 \
  --title="Absolute HTTP URL is accepted" \
  --intent="Validation policy accepts absolute HTTP URLs that satisfy product rules" \
  --review-mode="evidence" \
  --risk-level="medium" \
  --concern=policy_decision

spec ac create TECH-1 \
  --title="Absolute HTTPS URL is accepted" \
  --intent="Validation policy accepts absolute HTTPS URLs that satisfy product rules" \
  --review-mode="evidence" \
  --risk-level="medium" \
  --concern=policy_decision

spec ac create TECH-1 \
  --title="Same-host URL is rejected" \
  --intent="Validation policy rejects URLs whose host matches application host" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=policy_decision \
  --concern=abuse_case

spec ac create TECH-1 \
  --title="Malformed URL is rejected" \
  --intent="Validation policy rejects syntactically invalid URLs" \
  --review-mode="evidence" \
  --risk-level="medium" \
  --concern=policy_decision

spec ac create TECH-1 \
  --title="URL above product-defined length limit is rejected" \
  --intent="Validation policy rejects URLs that exceed configured runtime-safe length limit" \
  --review-mode="evidence" \
  --risk-level="medium" \
  --concern=policy_decision \
  --concern=runtime_boundary
```

Notice what happened here:
- Product spec no longer has to explain every edge case inline.
- Technical spec owns validation policy explicitly.
- AC concerns let us later filter only abuse cases / boundaries / policy-related ACs.

---

## TECH-2: Redirect resolution semantics

```bash
spec describe TECH-2
```

```plaintext
# Goal
Define how short URL resolution behaves at runtime.

# Covers
- redirect emits exactly one redirect response
- stored destination is used as-is
- missing short code handling
- no recursive downstream redirect resolution
- loop-boundary behavior at application level

# Notes
This spec exists because redirect semantics are security-sensitive and easy to misunderstand if left implicit.
```

ACs:

```bash
spec ac create TECH-2 \
  --title="Existing short URL returns exactly one redirect response" \
  --intent="Redirect handler emits one redirect response to stored destination and does not resolve downstream redirects itself" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=runtime_boundary \
  --concern=abuse_case

spec ac create TECH-2 \
  --title="Stored destination is used as-is for redirect" \
  --intent="Redirect handler uses persisted destination value without rewriting or recursively resolving it" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=runtime_boundary

spec ac create TECH-2 \
  --title="Missing short code returns not-found response" \
  --intent="Redirect handler returns not-found response when short code does not exist" \
  --review-mode="evidence" \
  --risk-level="medium" \
  --concern=runtime_boundary
```

---

## TECH-3: Short-code persistence and uniqueness

```bash
spec describe TECH-3
```

```plaintext
# Goal
Define how short links are stored and how uniqueness is guaranteed.

# Covers
- short code generation
- uniqueness guarantees
- DB constraints
- collision handling
- record shape / lifecycle

# Notes
This spec exists because persistence rules, collision strategy, and DB guarantees may evolve independently from user-visible flow.
```

ACs:

```bash
spec ac create TECH-3 \
  --title="Creating short URL persists destination and generated short code" \
  --intent="Persistence layer stores original destination and generated short code in durable record" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=policy_decision

spec ac create TECH-3 \
  --title="Generated short code is unique" \
  --intent="Persistence and generation logic prevent duplicate short codes among stored records" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=runtime_boundary

spec ac create TECH-3 \
  --title="Collision is handled without duplicate record creation" \
  --intent="If generated short code collides, system retries or fails safely without persisting duplicate short code" \
  --review-mode="evidence" \
  --risk-level="high" \
  --concern=runtime_boundary
```

Before we move on, lets finish with the product spec ACs:

```
spec ac create PRODUCT-1 \
  --title="User can create a short URL from valid input" \
  --intent="Submitting valid external HTTP/HTTPS URL creates a new record and shows generated short URL to the user" \
  --review-mode="visual" \
  --risk-level="high"

spec ac create PRODUCT-1 \
  --title="Invalid input is rejected with clear feedback" \
  --intent="Submitting invalid input shows validation error and does not create a short URL record" \
  --review-mode="visual" \
  --risk-level="high"

spec ac create PRODUCT-1 \
  --title="Opening short URL redirects to stored destination" \
  --intent="Opening existing short URL in browser redirects user to stored destination" \
  --review-mode="visual" \
  --risk-level="high"

spec ac create PRODUCT-1 \
  --title="Opening non-existing short URL shows not-found page" \
  --intent="Opening unknown short code shows not-found response/page instead of redirecting" \
  --review-mode="visual" \
  --risk-level="medium"
```

A quick note on `review-mode`:

* `visual` = human should watch UI/CLI behavior
* `evidence` = logs/DB/API/assertions are enough
* `mixed` = evidence first, but human may open replay for confirmation

That’s probably enough for MVP without overthinking `review_mode`.

---

6. At this point we now have one product spec and three technical specs.

Let's inspect the tree:

```bash
spec show PRODUCT-1
spec children PRODUCT-1
spec ac list PRODUCT-1
spec ac list TECH-1
spec ac list TECH-2
spec ac list TECH-3
```

This is already useful, even before we write any code, because we can answer:
- what is user-visible?
- what is internal design?
- which part of spec owns a specific rule?
- which ACs are policy decisions vs runtime boundaries vs abuse cases?

And that's exactly the point of decomposition:
not to add more text,
but to make intent easier to navigate.

---

7. Now we can decide how to validate specific ACs.

This is where another important convention comes in:

- spec level and validation level are separate axes
- any AC can have one or more plans
- plan should choose the cheapest validation surface that gives trustworthy evidence

Examples:
- Product ACs will often use the same surface the user experiences, for example browser E2E or CLI E2E
- Technical ACs may use API E2E, integration, or unit
- Infra ACs may use integration / contract / operational checks

For example:

- `PRODUCT-1 / User opens web page and receives short URL` -> browser E2E
- `TECH-1 / Same-host URL is rejected` -> API E2E or integration
- `TECH-2 / Application emits exactly one redirect` -> API E2E
- `TECH-3 / Collision is handled correctly` -> integration or unit, maybe plus one API E2E for confidence

---

8. Before writing code, I want current spec state to become first-class project history.

At this point, our source of truth is still internal tooling state (`spec.sqlite3`), but for Git we want something portable and human-readable.

I already did a bit of research on how this scales with multi-repo, and the main conclusion is: commit-linked tooling metadata should not be tightly embedded into authored spec files. The reason is simple — in a real system, specs may live separately from the application repository, code intelligence may be generated per repository and per commit, and runtime evidence may point to yet another revision. If we try to force all of that directly into committed spec artifacts, we make the workflow fragile and confusing very quickly.

So for MVP, I want to keep a clean separation:
- internal DB state is for tooling, linking, filtering, and future automation
- exported Markdown is for humans, Git history, and review
- repo/commit-specific metadata can live outside those exported files and be attached later by tooling

This way, even if someone uses only part of the system at first, the generated spec tree is still readable, versionable, and useful on its own.

Alright, lets move on.
Before commit, I export current specs and ACs into Markdown:

```bash
spec export --format=markdown --output=specs/
```

This generates a deterministic folder structure like:

```plaintext
specs/
  product/
    urls/
      create-and-use/
        spec.md
        ac/
          user-can-create-short-url-from-valid-input.md
          invalid-input-is-rejected-with-clear-feedback.md
          opening-short-url-redirects-to-stored-destination.md
          opening-non-existing-short-url-shows-not-found-page.md
  technical/
    urls/
      validation-policy/
        spec.md
        ac/
          absolute-http-url-is-accepted.md
          same-host-url-is-rejected.md
      redirect-resolution/
        spec.md
      persistence-and-uniqueness/
        spec.md
```

This means anyone can now read current spec state directly from repository files, without needing our tooling, SQLite, TUI, or GUI.

Now I stage exported specs together with any other project files and commit them:

```bash
git add specs/
stc commit
# editor opens
```

Commit message body could look like:

```plaintext
spec(product): initialize URL shortener MVP spec tree

# Context
We started from ambiguous requirements recorded in `requirements.md`.
The goal is to build a URL shortener application.

# Why
Before implementation, we translated those ambiguous requirements
into one product spec and an initial technical decomposition.
This already gives us clearer scope and makes the work easier to estimate.

The exported Markdown is a human-readable snapshot of the current spec state.
We want to commit that snapshot, while the tooling source of truth may live
elsewhere later (for example in a separate repo, website, or object storage).

# Verify
- spec show PRODUCT-1
- spec children PRODUCT-1
- spec ac list PRODUCT-1
- ls -R specs/
```

Important detail:
the commit itself should not mutate tracked spec files as a side effect.

So if later we want to record extra metadata like:
- which ACs this commit is linked to
- which repo/commit was indexed with SCIP
- which run used which commit

that metadata should live outside committed spec Markdown, for example in:
- tooling DB
- separate repo
- `.git` internal storage
- `git notes`

For MVP, the committed artifact is simply:
- exported Markdown spec tree
- normal human-readable commit message with Context / Why / Verify

9. Now I choose implementation platform.

This decision itself should be visible in history, because later we want to know *why* Phoenix exists in this repo.

So I initialize app:

```bash
mix phx.new url_shortener --live --database postgres
cd url_shortener
mix ecto.create
```

Then I commit project bootstrap and link it back to the spec:

```bash
git add .
stc commit
```

Commit message body:

```plaintext
build(app): initialize Phoenix LiveView project for PRODUCT-1

Context:
- PRODUCT-1 is a small CRUD-like web app with form flow + redirect flow
- We want strong conventions and fast scaffolding

Why:
- Phoenix gives us web/UI primitives quickly
- Erlang runtime is a good default for resilient web service

Verify:
- mix test
- mix phx.server
```

10. Now I need executable Plans for ACs.

Plan belongs to AC, and plan contains steps + assertions. That matches the ERD directly. 

For `AC-1`:

```bash
spec plan create AC-1 --runtime-kind="browser" --status="draft"
# -> { id: "PLAN-1", ac_id: "AC-1", runtime_kind: "browser", status: "draft" }

spec plan step add PLAN-1 --index=10 --op="goto" --description="Open http://localhost:4000/"
spec plan step add PLAN-1 --index=20 --op="type" --description='Fill URL input with "http://example.com"'
spec plan step add PLAN-1 --index=30 --op="click" --description='Press "Shorten" button'
spec plan step add PLAN-1 --index=40 --op="wait" --description="Wait until result is visible"

spec assertion add PLAN-1 \
  --kind="db_row_count_delta" \
  --description='`urls` table increases by 1'

spec assertion add PLAN-1 \
  --kind="ui_contains_text" \
  --description='Rendered page contains generated short URL'

spec assertion add PLAN-1 \
  --kind="db_field_equals" \
  --description='Newest `urls.original` equals submitted URL'
```

For `AC-2`:

```bash
spec plan create AC-2 --runtime-kind="browser" --status="draft"
# -> PLAN-2

spec plan step add PLAN-2 --index=10 --op="goto" --description="Open http://localhost:4000/"
spec plan step add PLAN-2 --index=20 --op="type" --description='Fill URL input with "not-a-url"'
spec plan step add PLAN-2 --index=30 --op="click" --description='Press "Shorten" button'

spec assertion add PLAN-2 --kind="db_row_count_delta" --description='`urls` table delta is 0'
spec assertion add PLAN-2 --kind="ui_contains_text" --description='Validation error is visible'
```

For `AC-3`:

```bash
spec plan create AC-3 --runtime-kind="browser" --status="draft"
# -> PLAN-3

spec plan step add PLAN-3 --index=10 --op="seed" --description='Insert known short URL row into `urls` table'
spec plan step add PLAN-3 --index=20 --op="goto" --description='Open short URL in browser'
spec plan step add PLAN-3 --index=30 --op="wait" --description='Wait for redirect to finish'

spec assertion add PLAN-3 --kind="http_status" --description='Initial response is redirect'
spec assertion add PLAN-3 --kind="browser_url_equals" --description='Final browser URL equals original URL'
```

I can inspect full artifact tree now:

```bash
spec ac show AC-1
spec plan show PLAN-1
spec plan steps PLAN-1
spec plan assertions PLAN-1
```

9. Now runtime enters the picture.

At this point engineer should not call `browser-worker` directly in normal flow.
Instead they run `runtime`, and runtime uses correct adapter under the hood.

First I bring environment up:

```bash
runtime env up --profile=url-shortener-dev
# -> starts app, database, browser worker, local artifact store
```

Then I execute plan:

```bash
runtime run PLAN-1 --spec PRODUCT-1
# -> { run_id: "RUN-1", result: "failed" | "passed", ... }
```

This creates `RUN`, `EVIDENCE_BUNDLE`, and `EVIDENCE_ARTIFACT` records, because every execution should leave behind inspectable evidence instead of only boolean pass/fail. Assertions are supposed to be connected to those artifacts so human can see what changed. 

10. If run failed, I inspect evidence:

```bash
runtime evidence list RUN-1
runtime evidence show RUN-1 --artifact-kind="screenshot"
runtime evidence show RUN-1 --artifact-kind="db_snapshot"
runtime evidence show RUN-1 --artifact-kind="browser_trace"
```

Or I open review UI / TUI:

```bash
review open RUN-1
# -> current step
# -> screenshots
# -> before/after DB state
# -> assertion results
# -> maybe replay
```

If I want to watch it live:

```bash
review watch PLAN-1 --live
```

Now human sees exactly what AC is doing and can answer:

* is this flow matching intent?
* is there visual mess?
* is the state change correct?
* are we checking the right thing?

11. Once AC is truly green, I record review decision:

```bash
review decide RUN-1 \
  --status="approved" \
  --note="UI shows generated short URL and urls table contains expected row"
```

That creates `REVIEW_DECISION` linked to the run. Again, that’s part of the MVP artifact chain we want. 

12. While implementing the feature, I repeat this loop:

* write a bit of Phoenix code
* run one plan
* inspect evidence
* approve/reject
* commit with spec/AC references

Example commit after AC-1 turns green:

```bash
git add .
stc commit
```

Commit message:

```plaintext
feat(urls): implement valid URL submission flow

Context:
- PRODUCT-1 / AC-1 requires user to submit valid URL and receive generated short URL

Why:
- This is the first happy-path slice of the feature
- Needed before validation and redirect flows can be tested

Verify:
- runtime run PLAN-1 --spec PRODUCT-1
- review open <latest RUN for PLAN-1>
```

13. Once feature is stable enough, I start linking code files back to the spec.

Manual linking first:

```bash
codeintel link file PRODUCT-1 lib/url_shortener/urls.ex \
  --reason="Core URL creation logic"

codeintel link file PRODUCT-1 lib/url_shortener_web/live/url_live.ex \
  --reason="Form rendering and success/error messages"

codeintel link file PRODUCT-1 lib/url_shortener_web/controllers/redirect_controller.ex \
  --reason="Short URL redirect flow"
```

These become `SPEC_FILE_LINK` records. 

14. After that I add SCIP index on top.

```bash
codeintel scip index --project=. --format=auto --output=.artifacts/url-shortener.scip
codeintel scip ingest .artifacts/url-shortener.scip
codeintel scip map PRODUCT-1
```

At first this can stay file-level only. Symbol-level can come later.

15. Now I can ask impact questions.

```bash
codeintel coverage PRODUCT-1
codeintel loc PRODUCT-1
codeintel complexity PRODUCT-1
codeintel files PRODUCT-1
```

And in PR / diff flow:

```bash
git diff --name-only main...HEAD > /tmp/changed-files.txt
blast-radius from-diff --files=/tmp/changed-files.txt
```

or:

```bash
codeintel blast-radius --base=main --head=HEAD
# -> PRODUCT-1 affected
# -> AC-1, AC-2, AC-3 should be rerun
```

16. At the end of this greenfield workflow, I have:

* ambiguous requirements preserved in `requirements.md`
* product spec in sqlite
* 3 ACs
* executable plans
* multiple runs with evidence
* review decisions
* commits linked to spec/AC ids
* file links
* initial codeintel / blast radius support

Only after this loop feels good do I start decomposing:

* product spec into smaller product specs
* maybe some product specs into technical/infra specs
* maybe runtime plans into reusable templates

---

A few design opinions from me, because they matter here:

The engineer probably needs only **five first-class CLIs** in MVP:

* `spec`
* `stc`
* `runtime`
* `review`
* `codeintel`

Everything else is either:

* external project tooling (`mix`, `git`, `docker`, etc.)
* internal worker process (`browser-worker`)
* or later specialization (`blast-radius` can even live under `codeintel` at first)

And one more thing: I would keep **platform choice** out of the product spec body itself.
“Phoenix LiveView because…” is useful, but it belongs more naturally either in:

* a lower-level technical spec, or
* a commit message / decision log

The product spec should mostly stay readable from user and business intent perspective.

If you want, I can now turn this into a polished `docs/bootstrap/04-url-shortener-workflow.md` replacement that reads like a real canonical workflow doc rather than a chat continuation.
