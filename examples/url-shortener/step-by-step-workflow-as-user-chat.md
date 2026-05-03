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

This decision itself should be visible in history, because later we want to know *why* Rails exists in this repo.

For the first MVP I choose Ruby on Rails.

Why Rails:
- The app is small and CRUD-like.
- Rails gives routing, controllers, views, validations, migrations, and tests with very little ceremony.
- The demo environment already exposes a Rails app on `http://localhost:3000`.
- SQLite is enough for the local MVP; persistence semantics still stay visible through the `urls` table.

Important: this is not product behavior.
Platform choice should not live in the product spec body.
It belongs in commit history, a decision log, or a lower-level technical note.

So I initialize the app:

```bash
rails new url_shortener --database=sqlite3
cd url_shortener
bin/rails db:create
```

If I am running inside the prepared demo container, startup can now prefer `/workspace/url_shortener` and serve it on port `3000`.

Then I commit project bootstrap and link it back to the spec:

```bash
# from repository root
git add url_shortener/
stc commit
```

Commit message body:

```plaintext
build(app): initialize Rails project for PRODUCT-1

Context:
- PRODUCT-1 is a small web app with form flow, persistence, and redirect flow.
- The first MVP needs a conventional stack that is easy to drive from browser runtime.

Why:
- Rails gives us routing, views, validation, migrations, and tests quickly.
- SQLite keeps the local demo self-contained while still giving us observable DB state.
- The demo environment already supports Rails on port 3000.

Verify:
- cd url_shortener
- bin/rails test
- bin/rails server -p 3000
```

10. Now I create the minimal Rails implementation shape.

Before writing behavior, I want the app structure to make the domain visible.

The product phrase "short URL" maps to a small `urls` table:

```plaintext
urls
- id
- original_url
- short_code
- created_at
- updated_at
```

`original_url` is the destination submitted by the user.
`short_code` is the local code used in the short link path.

I generate the first Rails objects:

```bash
cd url_shortener
bin/rails generate model Url original_url:text short_code:string
bin/rails generate controller Urls new create
bin/rails generate controller Redirects show
```

Then I adjust the migration so `short_code` is unique:

```ruby
add_index :urls, :short_code, unique: true
```

And I migrate:

```bash
bin/rails db:migrate
```

The intended Rails file ownership is now roughly:

- `app/models/url.rb` owns validation and short-code uniqueness rules.
- `app/controllers/urls_controller.rb` owns create flow.
- `app/views/urls/new.html.erb` owns form, success, and error UX.
- `app/controllers/redirects_controller.rb` owns runtime redirect behavior.
- `config/routes.rb` connects `/` and `/:short_code` to the right handlers.
- `db/migrate/*_create_urls.rb` owns durable persistence shape.

The route shape can be simple:

```ruby
root "urls#new"
resources :urls, only: [:new, :create]
get "/:short_code", to: "redirects#show", as: :short_url
```

I do not need the final production-grade implementation yet.
I only need enough Rails structure for Plans to execute against something concrete.

11. Now I need executable Plans for ACs.

Plan belongs to AC, but plan is not only steps + loose assertions.

The plan should contain:

- steps: what user/system does
- evidence objects: which objects we care about
- observations: when each object state is captured
- assertions: predicates over observations, step results, or literals

The detailed architecture and examples are in `runtime-plan-evidence-architecture.md`.

This matters because a vague assertion like `db_row_count_delta` is incomplete.
It must say which two observations are compared, for example `urls_after_submit.rows - urls_before.rows == 1`.

Because numeric AC ids depend on creation order, I first inspect product AC ids:

```bash
spec ac list PRODUCT-1
```

For readability below, I will use these names:

- `AC-CREATE`: User can create a short URL from valid input.
- `AC-INVALID`: Invalid input is rejected with clear feedback.
- `AC-REDIRECT`: Opening short URL redirects to stored destination.
- `AC-NOTFOUND`: Opening non-existing short URL shows not-found page.

In the real CLI calls, replace those names with the actual `AC-*` ids returned by `spec ac list PRODUCT-1`.

For `AC-CREATE`, I import a structured browser plan:

```bash
spec plan import plans/product-create-url.browser.rails.yml
# -> { id: "PLAN-1", ac_id: "AC-CREATE", runtime_kind: "browser", status: "draft" }
```

That plan contains roughly:

```yaml
steps:
  - id: open_form
    op: browser.goto
    url: http://localhost:3000/
  - id: fill_url
    op: browser.fill
    selector: "[data-testid='url-input']"
    value: http://example.com
  - id: submit
    op: browser.click
    selector: "[data-testid='shorten-button']"
  - id: wait_result
    op: browser.wait_for_selector
    selector: "[data-testid='short-url']"

evidence_objects:
  - id: urls_table
    kind: db.query
    adapter: sqlite
    query: select id, original_url, short_code from urls order by id
  - id: result_link
    kind: ui.locator
    adapter: playwright
    selector: "[data-testid='short-url']"

observations:
  - id: urls_before
    object: urls_table
    timing: before_step
    step: open_form
  - id: urls_after_submit
    object: urls_table
    timing: after_step
    step: wait_result
  - id: result_link_after_submit
    object: result_link
    timing: after_step
    step: wait_result

assertions:
  - id: one_url_row_inserted
    kind: collection_count_delta
    before: urls_before.rows
    after: urls_after_submit.rows
    equals: 1
  - id: submitted_url_persisted
    kind: field_equals
    source: urls_after_submit.rows[-1].original_url
    equals: http://example.com
  - id: generated_link_visible
    kind: string_starts_with
    source: result_link_after_submit.href
    prefix: http://localhost:3000/
```

For the other product ACs, I do the same:

```bash
spec plan import plans/product-invalid-url.browser.rails.yml
# -> PLAN-2

spec plan import plans/product-redirect.browser.rails.yml
# -> PLAN-3

spec plan import plans/product-not-found.browser.rails.yml
# -> PLAN-4
```

Each of those plan files should declare its own evidence objects and observation points.
For example, `PLAN-2` compares `urls_before` and `urls_after_error`, while `PLAN-3` compares redirect response evidence and final browser URL evidence.

I can inspect full artifact tree now:

```bash
spec ac show AC-CREATE
spec plan show PLAN-1
spec plan steps PLAN-1
spec plan observations PLAN-1
spec plan assertions PLAN-1
```

12. I add cheaper technical Plans where browser is not necessary.

Product ACs mostly use browser runtime because the user-visible behavior matters.
Technical ACs should use the cheapest trustworthy surface.

For example, `TECH-1` URL validation policy can be verified with Rails model tests:

```bash
spec plan import plans/tech-url-validation.ruby-unit.rails.yml
# -> PLAN-5
```

That plan observes a Ruby/Minitest report after `bin/rails test test/models/url_test.rb` and asserts that failures/errors are zero.

`TECH-2` redirect resolution can use HTTP-level evidence without full visual review:

```bash
spec plan import plans/tech-redirect-resolution.http.rails.yml
# -> PLAN-6
```

That plan observes the HTTP response for `GET /abc123` without following redirects and asserts that status and `Location` header match the stored destination.

`TECH-3` persistence and uniqueness can use a Rails integration or model test:

```bash
spec plan import plans/tech-short-code-uniqueness.ruby-unit.rails.yml
# -> PLAN-7
```

That plan observes the test report and, if needed, a JSON probe emitted by `bin/rails runner`.

This keeps the browser flow small, while still making technical policy explicit.

13. Now runtime enters the picture.

At this point engineer should not call `browser-worker` directly in normal flow.
Instead they run `runtime`, and runtime uses the correct adapter under the hood.

First I bring environment up:

```bash
runtime env up --profile=url-shortener-rails-dev
# -> starts Rails app, database, browser worker, local artifact store
```

Then I execute the first product plan:

```bash
runtime run PLAN-1 --spec PRODUCT-1
# -> { run_id: "RUN-1", result: "failed" | "passed", ... }
```

This creates `RUN`, `EVIDENCE_BUNDLE`, and `EVIDENCE_ARTIFACT` records, because every execution should leave behind inspectable evidence instead of only boolean pass/fail.
Assertions are supposed to be connected to those artifacts so human can see what changed.

For Rails URL shortener MVP, the most important evidence is:

- screenshot before submit
- screenshot after submit
- browser trace
- request/response metadata
- `urls` table before run
- `urls` table after run
- assertion results

14. If run failed, I inspect evidence.

```bash
runtime evidence list RUN-1
runtime evidence show RUN-1 --artifact-kind="screenshot"
runtime evidence show RUN-1 --artifact-kind="db_snapshot"
runtime evidence show RUN-1 --artifact-kind="browser_trace"
runtime evidence show RUN-1 --artifact-kind="http_trace"
```

Or I open review UI / TUI:

```bash
review open RUN-1
# -> current step
# -> screenshots
# -> before/after DB state
# -> request/response metadata
# -> assertion results
# -> maybe replay
```

If I want to watch it live:

```bash
review watch PLAN-1 --live
```

Now human sees exactly what AC is doing and can answer:

- is this flow matching intent?
- is there visual mess?
- is the state change correct?
- are we checking the right thing?
- did Rails persist exactly what we expected?

15. Once AC is truly green, I record review decision.

```bash
review decide RUN-1 \
  --status="approved" \
  --note="UI shows generated short URL and urls table contains expected original_url and short_code"
```

That creates `REVIEW_DECISION` linked to the run.
Again, that is part of the MVP artifact chain we want.

If the run is wrong but the tool passed, I reject it:

```bash
review decide RUN-1 \
  --status="rejected" \
  --note="Generated link is visible, but success page does not show enough context for user to copy it confidently"
```

The point is not to pretend automation replaces human judgment.
The point is to make human judgment easier and better attached to evidence.

16. While implementing the feature, I repeat this loop.

- write a small Rails slice
- run the smallest relevant plan
- inspect evidence
- approve or reject
- commit with spec/AC/run references

Typical implementation slices:

- create `urls` table and `Url` model
- implement URL validation policy
- implement short-code generation and uniqueness
- implement create form and success/error rendering
- implement redirect controller
- implement not-found behavior

Example commit after `AC-CREATE` turns green:

```bash
# from repository root
git add url_shortener/
stc commit
```

Commit message:

```plaintext
feat(urls): implement valid URL submission flow

Context:
- PRODUCT-1 / AC-CREATE requires user to submit valid URL and receive generated short URL.
- PLAN-1 is the browser plan for that happy path.

Why:
- This is the first user-visible slice of the URL shortener.
- It proves form rendering, persistence, short-code generation, and success feedback together.

Verify:
- cd url_shortener && bin/rails test
- runtime run PLAN-1 --spec PRODUCT-1
- review open <latest RUN for PLAN-1>
```

Example commit after invalid input is green:

```plaintext
fix(urls): reject invalid URL submissions

Context:
- PRODUCT-1 / AC-INVALID requires invalid input to show clear feedback without creating a record.
- TECH-1 owns the underlying URL validation policy.

Why:
- The create flow must not persist malformed or disallowed destinations.
- Clear error feedback is part of the product behavior, not only a backend concern.

Verify:
- cd url_shortener && bin/rails test
- runtime run PLAN-2 --spec PRODUCT-1
- review open <latest RUN for PLAN-2>
```

Example commit after redirect is green:

```plaintext
feat(urls): redirect short links to stored destinations

Context:
- PRODUCT-1 / AC-REDIRECT requires existing short URLs to redirect to stored destinations.
- TECH-2 owns redirect resolution semantics.

Why:
- Redirect behavior is the core consumption path for generated short URLs.
- The handler should use the stored destination directly and avoid recursive downstream resolution.

Verify:
- cd url_shortener && bin/rails test
- runtime run PLAN-3 --spec PRODUCT-1
- review open <latest RUN for PLAN-3>
```

17. Once product behavior is stable, I run the full MVP plan set.

```bash
runtime run PLAN-1 --spec PRODUCT-1
runtime run PLAN-2 --spec PRODUCT-1
runtime run PLAN-3 --spec PRODUCT-1
runtime run PLAN-4 --spec PRODUCT-1
```

For technical plans:

```bash
runtime run PLAN-5 --spec TECH-1
runtime run PLAN-6 --spec TECH-2
runtime run PLAN-7 --spec TECH-3
```

Then I review the product evidence first:

```bash
review open <RUN for PLAN-1>
review open <RUN for PLAN-2>
review open <RUN for PLAN-3>
review open <RUN for PLAN-4>
```

I do not need to visually review every model test if the evidence is boring and trustworthy.
But I do want the browser plans reviewed by a human, because the UI and redirect behavior are user-visible.

18. After the Rails implementation settles, I link code files back to specs.

Manual linking first:

```bash
codeintel link file PRODUCT-1 url_shortener/app/controllers/urls_controller.rb \
  --reason="URL creation flow"

codeintel link file PRODUCT-1 url_shortener/app/views/urls/new.html.erb \
  --reason="Form rendering and success/error messages"

codeintel link file PRODUCT-1 url_shortener/app/controllers/redirects_controller.rb \
  --reason="Short URL redirect flow"

codeintel link file TECH-1 url_shortener/app/models/url.rb \
  --reason="URL validation policy"

codeintel link file TECH-2 url_shortener/app/controllers/redirects_controller.rb \
  --reason="Redirect resolution semantics"

codeintel link file TECH-3 url_shortener/app/models/url.rb \
  --reason="Short-code generation and uniqueness"

codeintel link file TECH-3 url_shortener/db/migrate/*_create_urls.rb \
  --reason="Persistence shape and unique short_code index"
```

These become `SPEC_FILE_LINK` records.

This is deliberately manual at first.
MVP does not need perfect automatic mapping.
It needs a useful mapping that lets humans and later tools ask better questions.

19. After that I add code indexing on top.

```bash
codeintel scip index --project=url_shortener --format=auto --output=.artifacts/url-shortener.scip
codeintel scip ingest .artifacts/url-shortener.scip
codeintel scip map PRODUCT-1
codeintel scip map TECH-1
codeintel scip map TECH-2
codeintel scip map TECH-3
```

At first this can stay file-level only.
Symbol-level mapping can come later.

The important MVP boundary is:

- manual file links are enough to prove blast radius workflow
- SCIP ingestion can enrich those links later
- committed spec Markdown should not be mutated just because code index metadata changed

20. Now I can ask impact questions.

```bash
codeintel coverage PRODUCT-1
codeintel loc PRODUCT-1
codeintel complexity PRODUCT-1
codeintel files PRODUCT-1
```

And in PR / diff flow:

```bash
git diff --name-only main...HEAD > /tmp/changed-files.txt
codeintel blast-radius --files=/tmp/changed-files.txt
```

or:

```bash
codeintel blast-radius --base=main --head=HEAD
# -> PRODUCT-1 affected
# -> TECH-1 affected
# -> AC-CREATE, AC-INVALID, AC-REDIRECT, AC-NOTFOUND should be considered for rerun
# -> PLAN-1, PLAN-2, PLAN-3, PLAN-4 are recommended
```

This is the first point where the workflow becomes more than a better test runner.
Now a diff can answer:

- which specs are affected?
- which ACs should I rerun?
- which evidence should reviewer inspect?
- which files have no spec coverage?

21. At the end I export and commit the current artifact state again.

If specs, ACs, plans, or links changed during implementation, I export them:

```bash
spec export --format=markdown --output=specs/
```

Then I commit the stable MVP snapshot:

```bash
# from repository root
git add specs/ url_shortener/
stc commit
```

Commit message:

```plaintext
feat(urls): complete URL shortener MVP workflow

Context:
- PRODUCT-1 covers create, validation, redirect, and not-found behavior for short URLs.
- TECH-1, TECH-2, and TECH-3 capture validation, redirect, and persistence decisions.

Why:
- The first MVP should prove the full artifact chain, not just ship a small Rails app.
- We now have specs, ACs, plans, runs, evidence, review decisions, commits, and file links connected around one compact scenario.

Verify:
- cd url_shortener && bin/rails test
- runtime run PLAN-1 --spec PRODUCT-1
- runtime run PLAN-2 --spec PRODUCT-1
- runtime run PLAN-3 --spec PRODUCT-1
- runtime run PLAN-4 --spec PRODUCT-1
- review open <latest PRODUCT-1 runs>
- codeintel blast-radius --base=main --head=HEAD
```

Again, committed Markdown is the human-readable snapshot.
Run metadata, review decisions, code indexes, and commit links can live in tooling DB, git notes, or other metadata stores.

22. At the end of this greenfield workflow, I have:

- ambiguous requirements preserved in `requirements.md`
- one product spec
- three technical specs
- product ACs for create, invalid input, redirect, and not-found behavior
- technical ACs for validation, redirect semantics, and uniqueness/persistence
- executable plans
- Rails app implementation
- multiple runs with evidence
- review decisions
- commits linked to spec/AC ids
- file links from specs to Rails files
- initial codeintel / blast radius support

Only after this loop feels good do I start expanding the system:

- split product spec into smaller product specs if the product grows
- add infra specs for deployment/runtime constraints
- make runtime plans reusable as templates
- improve symbol-level code intelligence
- add richer review UI
- add CI jobs that recommend reruns from blast-radius output

---

A few design opinions from me, because they matter here:

The engineer probably needs only **five first-class CLIs** in MVP:

- `spec`
- `stc`
- `runtime`
- `review`
- `codeintel`

Everything else is either:

- external project tooling (`rails`, `git`, `docker`, etc.)
- internal worker process (`browser-worker`)
- later specialization (`blast-radius` can live under `codeintel` at first)

And one more thing: I would keep **platform choice** out of the product spec body itself.
"Rails because..." is useful, but it belongs more naturally either in:

- a lower-level technical spec
- a commit message
- a decision log

The product spec should mostly stay readable from user and business intent perspective.
