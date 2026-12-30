# Grass 0.1.1 🌱
Simple like Python, calls like Java/JavaScript, math and conditions like C/C++, safe like Rust, compiled to fast native code. No GC.

## Install (no other tools needed)
Download from https://dev.staffwind.ir/grass/ or GitHub Releases.
- **Windows x64:** unzip `grass-0.1.1-windows-x86_64.zip`, double-click `install.bat`, open a new terminal: `grass run examples\guess.gr`
- **Linux x64 / arm64:** `tar xzf grass-0.1.1-linux-x86_64.tar.gz && ./grass-0.1.1-linux-x86_64/install.sh`, then `grass run ~/.local/share/grass/examples/guess.gr`
Each package carries its own C backend (Zig 0.17.1), so nothing else has to be installed.

## Build from source (Rust + a C compiler)
    cd compiler/stage0 && cargo build --release
    ./target/release/grass0 run ../examples/math.gr
    ./target/release/grass0 build hello.gr -o hello     # native binary
    ./target/release/grass0 check hello.gr              # errors only
    ./target/release/grass0 emit-c hello.gr             # see generated C

## Hello
    print('Hello, Grass!')

## What 0.1 has
Variables `x = 1`, `fix` constants, text '...' with {x}, int/float/bool/str, struct, enum, lists Vec[T], maybe-values T? with
`else` and `??`, functions and methods, if/else, while, for, match (must cover every case), C/C++ math and bit operators with
overflow checks, console.write = '...' / console.write.server = '...', console.log, console.enter { ... input ... }, call-blocks `uuid(name) { c }`, files, program arguments.
The compiler catches typos ("did you mean"), wrong types, changing fixed values, missing match cases, unhandled none,
missing returns. Runtime never has undefined behaviour: bad index, /0, overflow stop with a clear message.

## Folders
compiler/ (stage0 compiler + examples + run_tests.sh) · apps/guess (Guess the Number v1) · docs/design/ (001 syntax, 002 concurrency for 1M requests,
003 math/conditions/maybe) · spec/ (full spec, draft 4: its syntax predates draft 2) · ROADMAP.md · assets/ (icons)

## Next
0.2: maps, modules/imports, errors `T ! E` + `?`, then the compiler rewritten in Grass itself (self-hosting).
Later: tasks + channels for one million concurrent requests (docs/design/002).
