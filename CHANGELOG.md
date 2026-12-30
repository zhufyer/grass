# Changelog
## 0.1.1 — Dec 30 2026
- The user's original syntax compiles exactly as written (examples/original.gr): `console.enter { }`, `console.write.server = ...`, `uuid(username) { c }` call-blocks, `if (...)`.
- Unused variables are now a warning; still an error when the name looks like a typo of another.

## 0.1.0 — Dec 30 2026
- Syntax draft 2: `x = 1`, `fix`, '...' strings, script mode, Java/JS-style calls, console.log/read, `on console.enter (msg)`.
- enum, exhaustive match, Vec[T], for-each, text ops, files, args.
- Maybe-values T?, none, `else` (must leave), `??`.
- C/C++ math and bit operators, ++/--, all compound assignments; overflow, /0 and shift checks.
- Checks: unused variable + did-you-mean, match coverage, fix immutability, script vars in functions, unhandled maybe.
- 7 examples, 18 must-fail tests (compiler/run_tests.sh). fib(35): ~0.02–0.04 s vs Python 0.99 s.
