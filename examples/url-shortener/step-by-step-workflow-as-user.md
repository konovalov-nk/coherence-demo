# Step 1. Gathering requirements.

`	1q1. I read a document called `requirements.md`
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
For demo purposes, lets start with a simple description that should be suitable for our tiny requirements doc.

Since 

4. So I'm gonna create this spec file manually from CLI, because we have nothing yet:

```
spec create --title="Create new short URL" --level="product" --status="draft"

# -> { id: PRODUCT-1, created_at: '2026-04-18-01:34:27', title: "Create new short URL", level: "product", status: "draft" }
```

This creates sqlite3 record in the table `specs`.

I want to add following description:

```plaintext
# Goal
User wants to store any valid URLs under a tiny short link they can share easily.

# Scenarios
- User opens UI on the web page, fills correct external link, presses "Shorten" button, receives a short URL
- ... more to follow
```

I can do this with:

```
spec describe PRODUCT-1
# -> default text editor opens i.e. micro, nano, vi, etc
# -> description is loaded into it
# -> after I put the text and exit, it is saved (kinda like `git commit` flow)
# -> would be nice to store history of changes for later auditing (roadmap-to-do)
```

or:

```
spec describe --file="/tmp/product-1-spec-description.md"
# -> replaces spec description field with file contents
```



(maximum length is what browser allows)

This would describe a very detailed path with all intermediate steps involved:
(1) reading initial ambiguous "prompt" aka "requirements": "You need to build a web service where you can submit a URL, and as a response receive a short URL. If you open short URL in a browser, it redirects you to full URL"
(2) writing down the initial (MVP) spec with limited thinking constraints, e.g. no more than 2-3 product specs, no more than 30 acceptance criteria, etc - using the spec-sqlite3 tool I described earlier. It would contain exact thinking process how we choose platform to develop on (e.g. this is "CRUD"-like app, so I'll go with Elixir/Phoenix LiveView because of scaffolding and convention over configuration; Rails also works but lets say we want to support large-scale deployment with limited resources, and Erlang model is perfect for this resilience), then what is the data model (`urls` table + fields { id, original, short, created_at, updated_at } and that's it), then we write our first spec ACs, scenarios, problem/goal/intent
(3) after first version of spec is initialized, we immediately commit it using stacked-commits tool, then we initialize Elixir app and commit the project structure, with link to this initial spec describing why we added Elixir/Phoenix, etc
(4) then we start implementing actual spec;

but before we can implement AC/Plan/Run/Evidence, we need to build this runtime engine that would allow e2e test to go through the platform as if it was a real user, run commands from Plan in sequence, capture all the data about the objects we're interested in (e.g. here we want to see before and after state of `urls` table, for every e2e AC), and then if AC assertions failed, the test would show failure + our runtime engine can visualize/replay what is happening when we run this specific AC in the browser, with human eyes looking on it

this runtime engine can be as simple as dagger (for CLI), where we launch two terminals: one allow human to "step through" plan manually and see the terminal execution environment (e.g. bash shell), and other terminal would display our objects (e.g. preview of `urls` table), alongside with current step in the plan (e.g. `curl POST /urls/new`)

OK now we have runtime. What is next?
We implement all ACs for the spec, one by one, and lets not care about breaking it down to technical spec yet.
So lets say we have 1 spec with 10 ACs fully built, tested, and engineer went through every single plan and looked at it with his own eyes, looking at exactly what matters (the `urls` table diffs, the error messages from API/UI, and/or the rendered UI forms for adding URL). Now we make sure that commit messages for those specs make sense with full context+why+verify (verify could be simply list of ACs to run for now and observe results).

(5) ok spec is done, commits make sense, don't break CI, and so on; what is next? well, remember what the spec-sqlite3 was about? we record specs as a list of DB entries, with levels, and so on; but we are missing SCIP indexes currently; so this step is figuring out how to (a) build SCIP indexes for our codebase and (b) how to link only those indexes that are relevant to our spec, that are actually used when ACs are running; and we don't even need to index it on symbol level, just file/class/method/maybe types-interfaces (that would trigger a cascade of failures unless we have a compiler/linter that can check types)

so after we linked codebase SCIP to spec, what we can now do?
- check how many lines of code spec takes
- spec/codebase coverage (how many editable files is covered by specs?)
- complexity/depth/performance/security metrics, anything I've missed that we can derive from static analysis of those files
- CI pipeline job that takes a git diff from PR -> which files changed -> which SCIP indexes affected -> which spec is under blast radius?

And then I think that's it for MVP, this is a solid plan that would show how to start with greenfield project, and how to integrate with our architecture. And  next step would be "decomposing monolith" into those tiny granular product specs (and then decomposing product s	pecs into technical/infra if we need it)
