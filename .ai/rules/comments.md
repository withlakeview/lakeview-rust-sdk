---
paths:
    - 'src/**'
    - 'scripts/**'
---

# Comments

## Comments a newcomer can read

A public item gets a doc comment that states its contract: what goes in, what comes out, what it promises. Anywhere else, write a comment only for a _why_ the code can't say. Names and types already say _what_ a thing is. A precondition becomes code: take the value as an argument, type it, or check it.

Write each comment for a developer who is new to this file and reads only the comment and the code under it. If they would have to open another file or set a breakpoint to follow it, rewrite it. If it tells them nothing the code doesn't, delete it.

- Plain words. Say what happens in concrete terms, then why.
- One idea per sentence. Split a sentence that carries a "so", a "because" and an "unless" at once.
- No private shorthand. A term from the API spec is fine; anything else gets plain words.
- Say it positively. "Stays quiet until it recovers", not "does not re-alert unless a non-degraded reading".
- Name the consequence: what leaks, breaks or floods if someone changes this line.
- No history: no ticket or PR numbers, no "now", "previously", "used to", "new".
- Short: most comments are one to three sentences.

Before:

    // Same key on the retry path so the write is deduped server-side.

After:

    // Every try of one write sends the same idempotency key. If an answer
    // is lost and the request is sent again, the API applies it only once.

## Comment style

No em dashes. A doc comment on a generated item comes from the spec's own text: fix the wording in the spec or in `scripts/generate.py`, not in `src/generated/`. An example in a doc comment is compiled by `cargo test --doc`, so it must build against the real API; mark one that would call Lakeview `no_run`.
