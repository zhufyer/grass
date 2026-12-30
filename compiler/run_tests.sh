#!/bin/bash
# Runs every example and every must-fail case. Exit 0 = all good.
export PATH=~/bin:~/.cargo/bin:$PATH
cd "$(dirname "$0")"
(cd stage0 && cargo build --release -q 2>/dev/null) || { echo "build failed"; exit 1; }
G=stage0/target/release/grass0; fail=0
for f in examples/*.gr; do
  if [ "$f" = examples/movx.gr ] || [ "$f" = examples/plugin.gr ] || [ "$f" = examples/original.gr ]; then out=$(printf "ali movx\nquit\n" | $G run $f 2>&1); else out=$($G run $f 2>&1); fi
  [ $? -eq 0 ] && echo "ok    $f" || { echo "FAIL  $f"; echo "$out"; fail=1; }
done
for f in examples/bad/*.gr; do
  out=$($G run $f 2>&1); c=$?
  [ $c -ne 0 ] && echo "ok    $f (rejected, exit $c)" || { echo "FAIL  $f was accepted"; fail=1; }
done
exit $fail
