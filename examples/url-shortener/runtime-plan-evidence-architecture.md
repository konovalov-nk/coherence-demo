# Runtime plan, evidence, and assertion architecture

This document refines the URL shortener MVP workflow around one problem: a plan is not just a list of steps plus loose assertions.

For useful review, a plan must say:

- which actions happen
- which objects we care about
- when those objects are observed
- how their state is captured
- which assertions compare which captured states
- which evidence artifacts support each assertion result

The first URL shortener examples should use this model instead of a vague assertion like `db_row_count_delta` with no explicit observation window.

## Core decision

`AcceptanceCriterion` is platform-neutral.

`Plan` is platform-specific.

That means one AC can have multiple plans:

- browser E2E plan with Playwright
- API plan with HTTP client
- Ruby unit plan with `bin/rails test`
- Node.js unit plan with `npm test`
- CLI plan with bash/process execution

The shared abstraction is not "one runtime that knows every language".
The shared abstraction is the artifact model:

```plaintext
AC
  -> Plan
       -> Steps
       -> Evidence objects
       -> Observations
       -> Assertions
  -> Run
       -> Step results
       -> Evidence snapshots/artifacts
       -> Assertion results
       -> Review decision
```

## Terms

### Step

A user-level or system-level action.

Examples:

- open a browser page
- type into a field
- click a button
- send an HTTP request
- run a shell command
- run a unit test file

Steps are not assertions.
Successful step execution only means the action was performed.

### Evidence object

A logical object whose state we care about.

Examples:

- `urls` DB table
- result link in the UI
- browser page URL
- HTTP response
- process stdout/stderr
- generated file
- Ruby test report
- Node.js test report
- temporary object emitted by a probe script

An evidence object is declarative.
It says what object exists and how to capture it, but not yet when to capture it.

### Observation

A concrete capture of an evidence object at a specific point in a run.

Examples:

- capture `urls` table before opening the form
- capture `urls` table after submit finishes
- capture result link text after success is visible
- capture stdout after command exits
- capture test report after unit test command exits

This is the missing piece in naive `db_row_count_delta` examples.
Delta must reference two observations explicitly.

### Evidence snapshot/artifact

The actual recorded state produced during a run.

Examples:

- JSON file containing rows from `urls`
- screenshot PNG
- Playwright trace zip
- HTTP response JSON
- stdout text file
- JUnit XML or JSON test report

An artifact is storage.
An observation is meaning.

For MVP, `EVIDENCE_ARTIFACT` can store files plus metadata like `object_id`, `observation_id`, and `step_id`.
Later, this should become normalized tables.

### Assertion

A predicate over observations, step results, literals, or derived values.

Examples:

- `count(urls_after.rows) - count(urls_before.rows) == 1`
- `result_link.href starts_with "http://localhost:3000/"`
- `response.status == 302`
- `test_report.failed == 0`
- `stdout contains "Initialized"`

Assertion evaluation produces `ASSERTION_RESULT`.
Each assertion result links back to the evidence snapshots/artifacts that were used to compute it.

## Suggested schema refinement

The current ERD already has `PLAN_STEP`, `ASSERTION`, `EVIDENCE_ARTIFACT`, `ASSERTION_RESULT`, and `ASSERTION_EVIDENCE_LINK`.

The missing model is the plan-level declaration of observable objects and observation points.

Suggested additions:

```plaintext
PLAN_EVIDENCE_OBJECT
- id
- plan_id
- name
- kind
- adapter_kind
- selector_or_query_or_command
- redaction_policy

PLAN_OBSERVATION
- id
- plan_id
- evidence_object_id
- name
- timing_kind        # before_step | after_step | during_step | after_run
- step_id

EVIDENCE_SNAPSHOT
- id
- run_id
- evidence_object_id
- observation_id
- artifact_id
- captured_at
- content_hash
- summary_json

ASSERTION_INPUT
- id
- assertion_id
- input_name
- source_kind        # observation | step_result | literal | derived
- source_ref
```

For MVP we can collapse `EVIDENCE_SNAPSHOT` into `EVIDENCE_ARTIFACT` metadata, but the conceptual model should still exist.

## Authoring format

CLI commands are useful for quick demos, but long plans should not be authored as dozens of shell commands.

Preferred MVP shape:

```bash
spec plan import plans/product-create-url.browser.yml
```

The plan file can be YAML or JSON.
The CLI can still provide helpers later, but the canonical authored object should be readable as one document.

## Example 1: Rails app, Playwright browser E2E

This validates product behavior: user creates a short URL from valid input.

The primary adapter is Playwright because the surface is browser behavior.
The DB observation uses a generic SQLite probe.
Rails itself is only the app profile.

```yaml
id: PLAN-create-url-browser-rails
ac_id: AC-CREATE
kind: browser_e2e
runtime:
  primary_adapter: playwright
  app_profile: rails-url-shortener
  execution_backend: local_or_dagger
  base_url: http://localhost:3000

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
    connection: rails_primary
    query: >
      select id, original_url, short_code, created_at, updated_at
      from urls
      order by id

  - id: result_link
    kind: ui.locator
    adapter: playwright
    selector: "[data-testid='short-url']"
    fields: [text, href]

  - id: page_screenshot
    kind: ui.screenshot
    adapter: playwright
    full_page: true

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

  - id: screenshot_after_submit
    object: page_screenshot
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

  - id: short_code_present
    kind: field_present
    source: urls_after_submit.rows[-1].short_code

  - id: generated_link_visible
    kind: string_starts_with
    source: result_link_after_submit.href
    prefix: http://localhost:3000/
```

Now `one_url_row_inserted` is unambiguous.
It compares `urls_before` and `urls_after_submit`, not some implicit global before/after state.

When this plan runs, the runtime stores artifacts like:

```plaintext
.artifacts/runs/RUN-1/
  steps.json
  observations/
    urls_before.json
    urls_after_submit.json
    result_link_after_submit.json
    screenshot_after_submit.png
  assertions.json
  playwright-trace.zip
```

The assertion result for `one_url_row_inserted` links to:

- `urls_before.json`
- `urls_after_submit.json`

The assertion result for `generated_link_visible` links to:

- `result_link_after_submit.json`
- `screenshot_after_submit.png`

## Example 2: Node.js app, HTTP/API plan

This validates similar behavior without a browser.

The primary adapter is HTTP.
The Node.js app is just a process launched by the runtime profile.

```yaml
id: PLAN-create-url-api-node
ac_id: AC-CREATE
kind: api_e2e
runtime:
  primary_adapter: http
  app_profile: node-url-shortener
  execution_backend: local_or_dagger
  base_url: http://localhost:3000
  app_start:
    command: npm run dev
    cwd: node_url_shortener
    readiness:
      kind: http_get
      url: http://localhost:3000/health

steps:
  - id: create_url
    op: http.request
    method: POST
    url: http://localhost:3000/urls
    json:
      original_url: http://example.com

evidence_objects:
  - id: create_response
    kind: http.response
    adapter: http
    step: create_url

  - id: urls_table
    kind: db.query
    adapter: sqlite
    connection: node_primary
    query: >
      select id, original_url, short_code
      from urls
      order by id

observations:
  - id: urls_before
    object: urls_table
    timing: before_step
    step: create_url

  - id: response_after_create
    object: create_response
    timing: after_step
    step: create_url

  - id: urls_after_create
    object: urls_table
    timing: after_step
    step: create_url

assertions:
  - id: response_created
    kind: field_in
    source: response_after_create.status
    values: [200, 201]

  - id: one_url_row_inserted
    kind: collection_count_delta
    before: urls_before.rows
    after: urls_after_create.rows
    equals: 1

  - id: response_contains_short_url
    kind: field_matches_regex
    source: response_after_create.json.short_url
    regex: "^http://localhost:3000/[A-Za-z0-9_-]+$"
```

This plan is not tied to Rails or Node test frameworks.
It only needs:

- process launcher
- HTTP client
- DB probe

## Example 3: Playwright as a browser adapter

Playwright should not be treated as "the Node.js runtime".
It is the browser adapter.

The same Playwright adapter can drive:

- Rails app
- Node.js app
- static frontend
- any web service reachable through a browser

Example focused on browser evidence:

```yaml
id: PLAN-invalid-url-browser
ac_id: AC-INVALID
kind: browser_e2e
runtime:
  primary_adapter: playwright
  app_profile: rails-url-shortener
  base_url: http://localhost:3000

steps:
  - id: open_form
    op: browser.goto
    url: http://localhost:3000/

  - id: fill_invalid_url
    op: browser.fill
    selector: "[data-testid='url-input']"
    value: not-a-url

  - id: submit
    op: browser.click
    selector: "[data-testid='shorten-button']"

  - id: wait_error
    op: browser.wait_for_selector
    selector: "[data-testid='url-error']"

evidence_objects:
  - id: error_message
    kind: ui.locator
    adapter: playwright
    selector: "[data-testid='url-error']"
    fields: [text]

  - id: current_page
    kind: browser.page_state
    adapter: playwright
    fields: [url, title]

  - id: urls_table
    kind: db.query
    adapter: sqlite
    connection: rails_primary
    query: select id from urls order by id

observations:
  - id: urls_before
    object: urls_table
    timing: before_step
    step: open_form

  - id: error_after_submit
    object: error_message
    timing: after_step
    step: wait_error

  - id: page_after_submit
    object: current_page
    timing: after_step
    step: wait_error

  - id: urls_after_submit
    object: urls_table
    timing: after_step
    step: wait_error

assertions:
  - id: validation_error_visible
    kind: string_contains
    source: error_after_submit.text
    contains: invalid

  - id: no_row_inserted
    kind: collection_count_delta
    before: urls_before.rows
    after: urls_after_submit.rows
    equals: 0

  - id: still_on_create_page
    kind: string_equals
    source: page_after_submit.url
    equals: http://localhost:3000/
```

## Example 4: CLI / bash plan

CLI plans use a process adapter.

They should capture command result objects: exit code, stdout, stderr, and files.

```yaml
id: PLAN-cli-init
ac_id: AC-CLI-INIT
kind: cli_e2e
runtime:
  primary_adapter: process
  execution_backend: local_or_dagger
  cwd: /workspace/tmp/stc-demo

steps:
  - id: init_repo
    op: process.run
    command: git init

  - id: stc_init
    op: process.run
    command: stc init

  - id: stc_status
    op: process.run
    command: stc status --json

evidence_objects:
  - id: stc_init_result
    kind: process.result
    adapter: process
    step: stc_init
    fields: [exit_code, stdout, stderr]

  - id: stc_status_result
    kind: process.result
    adapter: process
    step: stc_status
    fields: [exit_code, stdout, stderr, json]

  - id: stc_config_file
    kind: file.stat
    adapter: filesystem
    path: .stc/config.toml

observations:
  - id: init_result_after_run
    object: stc_init_result
    timing: after_step
    step: stc_init

  - id: status_result_after_run
    object: stc_status_result
    timing: after_step
    step: stc_status

  - id: config_after_init
    object: stc_config_file
    timing: after_step
    step: stc_init

assertions:
  - id: init_exits_zero
    kind: field_equals
    source: init_result_after_run.exit_code
    equals: 0

  - id: config_created
    kind: field_equals
    source: config_after_init.exists
    equals: true

  - id: status_reports_initialized
    kind: field_equals
    source: status_result_after_run.json.initialized
    equals: true
```

For local debugging, CLI plans can optionally use a PTY adapter so the user can watch a real terminal.
For matrix runs, prefer deterministic non-interactive process execution.

## Example 5: Ruby unit test plan

Unit plans should usually let the language test framework own fine-grained assertions.

The workflow system records:

- what test command ran
- which report was produced
- whether the test framework passed
- any useful object snapshots emitted by probe scripts

For Rails/Minitest:

```yaml
id: PLAN-ruby-url-validation-unit
ac_id: TECH-1-MALFORMED-URL-REJECTED
kind: unit_test
runtime:
  primary_adapter: ruby_test
  execution_backend: local_or_dagger
  cwd: url_shortener

steps:
  - id: run_model_test
    op: test.run
    command: bin/rails test test/models/url_test.rb

evidence_objects:
  - id: test_report
    kind: test.report
    adapter: ruby_minitest
    step: run_model_test
    fields: [status, total, failures, errors, skipped]

  - id: test_stdout
    kind: process.stdout
    adapter: process
    step: run_model_test

observations:
  - id: report_after_test
    object: test_report
    timing: after_step
    step: run_model_test

  - id: stdout_after_test
    object: test_stdout
    timing: after_step
    step: run_model_test

assertions:
  - id: ruby_tests_pass
    kind: field_equals
    source: report_after_test.failures
    equals: 0

  - id: ruby_tests_have_no_errors
    kind: field_equals
    source: report_after_test.errors
    equals: 0
```

If we want to observe a temporary Ruby object directly, use an explicit probe step:

```yaml
steps:
  - id: probe_invalid_url_object
    op: probe.run
    command: >
      bin/rails runner 'require "json"; u = Url.new(original_url: "not-a-url");
      u.valid?; puts JSON.generate(valid: u.valid?, errors: u.errors.to_hash)'

evidence_objects:
  - id: invalid_url_probe
    kind: process.json_stdout
    adapter: process
    step: probe_invalid_url_object

observations:
  - id: invalid_url_state
    object: invalid_url_probe
    timing: after_step
    step: probe_invalid_url_object

assertions:
  - id: invalid_url_is_invalid
    kind: field_equals
    source: invalid_url_state.json.valid
    equals: false
```

This avoids making `runtime-core` understand Ruby objects.
Ruby produces JSON; runtime stores and asserts on JSON.

## Example 6: Node.js unit test plan

For Node.js, use the project test runner and normalize its report.

Example with Vitest/Jest-style JSON output:

```yaml
id: PLAN-node-short-code-unit
ac_id: TECH-3-GENERATED-CODE-UNIQUE
kind: unit_test
runtime:
  primary_adapter: node_test
  execution_backend: local_or_dagger
  cwd: node_url_shortener

steps:
  - id: run_unit_tests
    op: test.run
    command: npm test -- --reporter=json --outputFile=.artifacts/test-report.json

evidence_objects:
  - id: test_report
    kind: test.report
    adapter: node_test_report
    path: .artifacts/test-report.json

  - id: npm_stdout
    kind: process.stdout
    adapter: process
    step: run_unit_tests

observations:
  - id: node_report_after_test
    object: test_report
    timing: after_step
    step: run_unit_tests

  - id: npm_stdout_after_test
    object: npm_stdout
    timing: after_step
    step: run_unit_tests

assertions:
  - id: node_tests_pass
    kind: field_equals
    source: node_report_after_test.failed
    equals: 0
```

If a Node object needs to be observed directly, prefer a probe that prints JSON:

```yaml
steps:
  - id: probe_generator
    op: probe.run
    command: node scripts/probe-short-code-generator.mjs

evidence_objects:
  - id: generator_probe
    kind: process.json_stdout
    adapter: process
    step: probe_generator

assertions:
  - id: generated_codes_are_unique
    kind: field_equals
    source: generator_probe.json.unique
    equals: true
```

Again, runtime does not need to understand JavaScript heap objects.
Node emits structured evidence.

## Runtime architecture

`runtime-core` should stay language-agnostic.

It owns:

- loading plan IR
- resolving runtime profile
- preparing fixtures/world state
- scheduling observations around steps
- calling adapters
- storing evidence artifacts
- evaluating assertions
- assembling run bundle

Adapters should be small and explicit:

```plaintext
runtime-core
  -> process adapter          # run commands, capture stdout/stderr/exit code
  -> filesystem adapter       # stat/read generated files
  -> sql probe adapter        # query SQLite/Postgres/etc
  -> http adapter             # request/response evidence
  -> playwright adapter       # browser actions and browser evidence
  -> ruby test report adapter # normalize Minitest/RSpec output
  -> node test report adapter # normalize Jest/Vitest/etc output
```

There should not be a full custom runtime engine per programming language.

There may be thin language helpers for:

- app startup profile
- test report parsing
- common probe command templates
- fixture setup convenience

## Where Dagger fits

Dagger is an execution backend, not the artifact model.

Use Dagger for:

- reproducible containers
- dependency setup
- service orchestration
- running Rails/Node/CLI commands in clean environments
- collecting files from container outputs

Do not make Dagger the only way to understand a plan.

The same plan should be runnable through:

- local backend for fast debugging
- Dagger backend for reproducible matrix/CI evidence

Conceptually:

```plaintext
Plan IR
  -> runtime-core
       -> adapter calls
            -> local backend OR dagger backend
       -> normalized evidence bundle
```

## Reducing authoring friction

Writing every plan by hand at full detail will be annoying.

The solution is not to hide the model.
The solution is templates/macros that expand into the model.

Example template:

```yaml
template: web_form_creates_db_row
params:
  url: http://localhost:3000/
  fill:
    selector: "[data-testid='url-input']"
    value: http://example.com
  submit:
    selector: "[data-testid='shorten-button']"
  success_selector: "[data-testid='short-url']"
  db:
    object: urls_table
    connection: rails_primary
    query: select id, original_url, short_code from urls order by id
  expected:
    inserted_rows: 1
    original_url: http://example.com
```

This can expand to the explicit plan from Example 1.

So the system can support two views:

- authored compact plan
- expanded executable plan

Review/debug UI should show the expanded plan and captured evidence.

## MVP recommendation

For the first MVP, implement only these surfaces:

- Playwright browser adapter
- process/CLI adapter
- SQLite query probe
- HTTP request adapter
- Ruby test report adapter
- Node test report adapter
- YAML/JSON plan import

Do not start with symbol-level object introspection.

For Ruby and Node unit tests, let test frameworks perform deep in-language assertions and normalize their reports.
When the workflow needs object state, ask the language to emit JSON through an explicit probe command.

This gives us useful evidence without building a large runtime engine for every language.
