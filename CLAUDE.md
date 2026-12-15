# rust-lessons

Runnable Rust lessons. Each lesson is one test file in `tests/` that teaches one concept.

## Every session
- **Start:** `git pull`, then read `PROGRESS.md` and tell the student where they are in 3 lines or fewer.
- **End (or when the student stops):** rewrite `PROGRESS.md` (done, next, open questions), then commit and push.
  The student studies on two machines, so anything not pushed is lost to the other one.

## Writing and running lessons
- **Writing or changing a lesson:** follow `.claude/skills/write-rust-lesson/SKILL.md` (the `write-rust-lesson` skill).
- **Run one lesson:** `cargo test --test l<NN>_<name>`. **Everything:** `cargo test`, then `cargo clippy --all-targets`.
- Leave every `// TRY:` line commented out in what you commit, so the lessons always build.

## The student
- Knows Scala/ZIO, Python, TypeScript and a bit of Ruby. No C/C++: explain memory ideas (stack, heap, pointers) from
  scratch.
- Keep replies short: one point at a time, at most one question per reply, and stop at natural pauses.

## Rules
- This project must not reference any product, company or code outside it.
