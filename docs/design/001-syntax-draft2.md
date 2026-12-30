# 001 — Syntax draft 2 and Grass-0 phase-1 features
Status: implemented in grass0 (Dec 30 2026). Syntax proposal came from the user; not yet frozen.

## Why
The user found draft-1 syntax (`let`/`var`, `fn main` everywhere) unpleasant. Goal: take only the successful pattern
from each language (Python readability, Go simplicity, Rust safety, Kotlin brevity) into one coherent, predictable language.

## Rules (each fits one sentence)
1. `x = 1` makes a variable; writing `x = 2` later changes it.
2. `fix x = 1` makes a value that can never change.
3. Code outside functions runs from top to bottom.
4. Functions only see their parameters, never outside variables.
5. Text uses '...' or "...", and `{name}` puts a value inside.
6. `if` parentheses are optional.
7. Output, the user's way: `console.write = 'hi'` or `console.write.server = 'hi'` (the call form `console.write('hi')` / `console.log` also works).
8. Event blocks, the user's way: `console.enter { ... input ... }` (also `on console.enter (msg) { }`).
8b. Call-blocks: `uuid(username) { ... c ... }` runs the block with the function's answer as `c` (only if there is one).
9. `match` must cover every case, or end with `_`.
10. A variable you make but never use is an error (this is what catches typos under rule 1).

## Safety guarantees added
- Typo safety: rule 1 alone would let `usrname = 5` silently make a new variable; rule 10 + "Did you mean" turns it into a compile error.
- Exhaustive match over enums; duplicate and unreachable arms rejected.
- Lists and text are bounds-checked at runtime (panic, exit 101) — never undefined behaviour.
- `fix` lists cannot push/pop; `fix` struct fields cannot change.

## Known limits (stage0 only)
Heap text/lists are never freed; lists alias on copy. Ownership arrives with grassc (roadmap phase 3).
`on` knows only `console.enter`; `uuid (name) {}` from the user's sample is undecided (meaning not yet given).

## Performance
fib(35): 0.021 s (Grass→C→native) vs 0.99 s (Python 3), aarch64 sandbox, Dec 30 2026.

## Backward compatibility
`let`/`var` now give a clear error with the fix. All examples were migrated.
