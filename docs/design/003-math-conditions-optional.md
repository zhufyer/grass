# 003 — Math, conditions (C/C++ style) and maybe-values
Status: implemented in grass0 0.1.0 (Dec 30 2026).
- Operators like C/C++: + - * / %, & | ^ ~ << >>, all compound forms (+= ... >>=), x++ / x-- (statements only).
- Safety unlike C: integer + - * overflow, /0, %0 and shifts outside 0..63 panic (exit 101) instead of undefined behaviour.
- Precedence: bit ops bind tighter than comparisons, so `x & 1 == 1` works (fixes C's trap). Chained comparisons rejected.
- Maybe-values: `T?`, `none`, `x = maybe else { must leave }`, `maybe ?? fallback`. Using a maybe-value in math is a compile error.
- Calls Java/JS style: obj.method(args), console.log, msg.reply. Events: `on console.enter (msg) { msg.text msg.sender }`.
- Measured: fib(35) 0.021 s vs Python 0.99 s (overflow checks included at time of 001; re-measure below).
