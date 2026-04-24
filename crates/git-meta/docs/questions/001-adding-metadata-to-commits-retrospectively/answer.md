# Question
- git commit can store some metadata via `git notes` for example
- I think we can go back in history and retrospectively add spec ids this commit refers to, and it could be array of spec ids (because people commit fixes for multiple specs all the time)

so intstead of git notes via key: value pair, is there a better approach we can design? because I think here are two problems:
1. to push this into remote repo protected master branch, you'd have to force push since you're changing history (but maybe you can simply push `.git/refs/notes` in case it doesn't exist yet?)
2. git notes might be already used by something else, I'd rather do something like git spec-notes maybe

# Answer

Yeah — I’d still use **notes**, but I would **not** use the default notes ref, and I would **not** treat them as loose `key: value` text.

I’d design it as:

* a **dedicated notes namespace**, like `refs/notes/specs`
* one **structured payload per commit**, probably JSON
* your own thin wrapper command, e.g. `git spec-notes ...`, that reads/writes only that namespace

That gets you the good part of notes — metadata attached to commits **without changing the commit object itself** — while avoiding the “shared global scratchpad” feeling of plain `refs/notes/commits`. Git notes are explicitly meant to supplement commits “without touching the objects themselves,” and Git lets you override the default notes ref instead of using `refs/notes/commits`. ([Git][1])

So for your two problems:

## 1. Do you need a force-push?

**No, not for notes.**

If you attach metadata through notes, you are **not rewriting commit history**. You’re updating a separate ref under `refs/notes/...`, not changing `main` or the commit SHA. So protected `master/main` is not the issue here. The thing you push is the notes ref itself, using a normal refspec. Git remotes can have arbitrary push/fetch refspecs, not just branches. ([Git][1])

So the model is more like:

```bash
git push origin refs/notes/specs
git fetch origin refs/notes/specs:refs/notes/specs
```

Or configure the remote once so it always fetches/pushes that ref.

You’d only get into “force” territory if two people diverged on the same notes ref and you tried to overwrite it instead of merging it. But that is a **notes-ref conflict problem**, not a branch-history rewrite problem. Git notes even has merge strategies and rewrite-copy behavior for notes refs. ([Git][2])

## 2. What if notes are already used by something else?

That’s exactly why I’d use a **custom namespace**.

Git supports notes outside the default `refs/notes/commits`, and `git log` can display notes from multiple refs or a specific one. So using something like `refs/notes/specs` or `refs/notes/yourtool/specs` is normal and avoids stepping on other tools. ([Git][1])

So yes, your instinct is right:

> not `git notes` as “the place”, but effectively **`git spec-notes` as your product command** backed by a dedicated notes ref

That’s the clean design.

---

## What I’d store

Not key-value text.

I’d store a **schema-versioned JSON document** per commit, something like:

```json
{
  "schema_version": 1,
  "spec_ids": ["SCIP-AUTH-001", "SCIP-AUTH-003"],
  "ac_ids": ["AC-5", "AC-8"],
  "links": [
    {
      "spec_id": "SCIP-AUTH-001",
      "reason": "implements token invalidation on logout"
    }
  ],
  "verify": {
    "plans": ["PLAN-AC-5", "PLAN-AC-8"]
  },
  "updated_by": "nik",
  "updated_at": "2026-04-16T21:30:00Z",
  "source": "manual"
}
```

Why JSON:

* arrays are natural
* schema versioning is easy
* your Rust tools can parse it trivially
* later you can enrich it without inventing a mini parser

If you want nicer diffs for humans, YAML is okay, but JSON is safer for tools.

---

## The design I’d actually recommend

### Primary metadata store

Use **notes in `refs/notes/specs`** as the mutable Git-attached metadata layer.

### Command surface

Wrap it in your own CLI:

* `stc spec-note add <commit> --spec SCIP-123`
* `stc spec-note show <commit>`
* `stc spec-note sync`
* `stc spec-note list --spec SCIP-123`

Internally it still uses notes, but the user never has to think about raw `git notes`.

### Remote config

Teach your tool to configure:

* fetch `refs/notes/specs`
* push `refs/notes/specs`

for the chosen remote.

### Display

If you want notes visible in normal history views, Git can display notes from configured refs, and multiple notes refs can be shown together. ([Git][3])

### Rewrite behavior

If people later rebase/amend commits, configure note-copying for your notes ref via `notes.rewriteRef`, otherwise the note can stay attached to the old commit instead of the rewritten one. Git supports copying notes during `amend` and `rebase`, but you have to configure which notes refs should be copied. ([Git][2])

That last bit matters a lot for your workflow.

---

## One thing I would *not* do

I would not make the notes payload the **only** source of truth forever.

Use notes as the **Git-local attachment layer**, but also ingest them into your spec SQLite DB / artifact graph.

So:

* notes = convenient metadata attached to commits
* SQLite / spec store = query engine, reporting, blast radius, joins, review history

That way you get the best of both:

* metadata travels with Git
* analysis lives in a real database

---

## Alternative: commit trailers

There is one serious alternative: **commit trailers** in the commit message itself, like:

```text
Spec: SCIP-AUTH-001
Spec: SCIP-AUTH-003
AC: AC-5
AC: AC-8
```

That has one huge advantage:

* visible everywhere, including GitHub/GitLab UIs, grep, blame, patches

But it has one huge downside for your use case:

* retrospective edits require **history rewrite**

So for your “go back in history later and attach spec IDs” requirement, trailers are worse.

My opinion:

* **trailers** for metadata known at commit time
* **notes** for metadata added or corrected later

That hybrid is very strong.

---

## My recommendation in one sentence

Build **`git spec-notes` on top of `refs/notes/specs` with schema-versioned JSON**, push/fetch that ref explicitly, and mirror it into your SQLite artifact graph.

That gives you:

* no branch history rewrite
* no collision with other notes users
* retroactive annotation
* multiple spec IDs per commit
* future room for ACs, verify plans, confidence, reviewer decisions

That’s the design I’d bet on.

[1]: https://git-scm.com/docs/git-notes "Git - git-notes Documentation"
[2]: https://git-scm.com/docs/git-notes/2.38.0 "Git - git-notes Documentation"
[3]: https://git-scm.com/docs/git-log "Git - git-log Documentation"

# Follow-up

this should live in git-meta, correct?
just answer one paragraph, I'll add it into the workspace folder as a "thing to do after MVP"

# Answer

Yes — this fits `git-meta` very naturally: `git-meta` should own commit-associated metadata extraction and attachment logic, including parsing commit trailers, reading/writing your dedicated notes namespace like `refs/notes/specs`, syncing that metadata into the artifact graph, and exposing a clean API/CLI for “what specs/ACs/verify items does this commit refer to?”; I’d keep it explicitly **post-MVP** though, because manual commit-to-spec links are enough to prove the core loop first, and notes/trailer synchronization is valuable but not required to validate the main product idea.
