# Grass compiler

- `stage0/` — grass0, the throwaway bootstrap compiler written in Rust (user decision, Dec 30 2026).
  Compiles the Grass-0 subset to C, then to a native binary via `cc` (CC env var).
  Its only job: compile `grassc` (the real compiler, written in Grass) the first time. Deleted after self-hosting.
- `examples/lists.gr` (enum/match/Vec/text/files), `examples/movx.gr` (user's example, script mode + on console.enter), `examples/kids.gr`, `examples/pet.gr`
- `examples/game.gr` — working sample (structs, defaults, methods, mut self, loops, interpolation, recursion).
- `examples/bad/` — programs the compiler must reject (immutability, mut self, missing return, types, unknown names, missing fields) and `div.gr` (runtime panic on divide by zero instead of UB).

## Grass-0 subset (supported by grass0, syntax draft 2 — Dec 30 2026)
Variables: `x = 1` makes a variable (first `=`), later `x = 2` changes it; `fix X = 1` never changes;
typed: `nums: Vec[int] = []`. `let`/`var` are gone (friendly error). Strings: '...' or "...", `{expr}` interpolation anywhere.
Script mode: code outside functions runs top to bottom (no `fn main` needed); functions cannot see script variables.
Types: int(i64) i32 float(f64) bool str, struct (defaults), enum, Vec[T]. impl methods with self / mut self (also on enums).
Control: if/else if/else (parens optional), while, `for i in a..b`, `for x in list`, match (enum cases, numbers, text, `_`),
break/continue/return, tail-expression return. `on console.enter { ... input ... }` reads lines until EOF or break.
Ops: + - * / % (text + text concat), == != < <= > >= && || !, += -= *= /= (+= on text).
Built-ins: print, console.write, console.read, str(x), int(x), float(x), char(byte), read_file, write_file, args(), exit, panic.
Text: s.len() s.byte(i) s.slice(a,b) s.has(t). List: v.len() v.push(x) v.pop() v[i] v[i] = x.
Compile-time checks: unknown names/types/fields/cases with "Did you mean ...?", arity, types, immutability (fix, params,
self, loop var), mut-self, missing return on any path (match-aware), unused expression, UNUSED VARIABLE (catches typos
that would silently create a new variable), no shadowing, chained comparisons, recursive structs, match coverage
(missing enum cases listed, duplicates, arms after `_`), script vars used inside functions.
Runtime panics (exit 101, never undefined behaviour): division by zero, list index out of range, pop on empty,
byte/slice out of range, bad int(), unreadable file.
Memory: stage0 never frees heap text/lists (throwaway bootstrap); real ownership comes in grassc (phase 3).
Lists are shared on copy (`b = a` points at the same list) — documented stage0 limitation.

## Tests
  ./run_tests.sh      # builds grass0, runs every examples/*.gr and checks every examples/bad/*.gr is rejected
Speed check (Dec 30 2026, aarch64 sandbox): fib(35) 0.021 s in Grass vs 0.99 s in Python 3 (~45x).

## Build (sandbox)
Rust via rustup in ~/.cargo; C compiler = zig cc wrapper at ~/bin/cc (pip ziglang; maps -lgcc_s→-lunwind, target aarch64-linux-gnu).
  export PATH=~/bin:~/.cargo/bin:$PATH
  cd stage0 && cargo build --release
  ./target/release/grass0 run ../examples/game.gr

## Next (Grass-0 → enough to write grassc)
maps, modules/imports, `T ! E` and `?`, enums with data, then the grassc lexer in Grass.
Then: write grassc lexer in Grass.
