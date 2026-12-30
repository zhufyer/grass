// grass0: the Grass stage-0 bootstrap compiler (written in Rust, throwaway).
// Compiles the Grass-0 subset to C, then to a native binary with the system C compiler.
// Its only job: compile the real Grass compiler (grassc, written in Grass) the first time.
mod ast;
mod codegen;
mod lexer;
mod parser;

use std::path::Path;
use std::process::{exit, Command};

const VERSION: &str = "0.1.1";
const USAGE: &str = "grass0 0.1.1 - Grass stage-0 compiler

usage:
  grass0 build <file.gr> [-o out]   compile to a native binary
  grass0 run   <file.gr>            compile and run
  grass0 emit-c <file.gr>           print the generated C
  grass0 check <file.gr>            check only (types, names, mutability)

env: CC selects the C compiler (default: cc)";

fn compile_to_c(path: &str) -> Result<String, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
    let toks = lexer::lex(&src, 1).map_err(|e| format!("{}:{}", path, e))?;
    let prog = parser::Parser::new(toks, path).program()?;
    codegen::Gen::new(&prog, path).generate()
}

fn bundled_zig() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let name = if cfg!(windows) { "zig.exe" } else { "zig" };
    for cand in [dir.join("zig").join(name), dir.join("..").join("lib").join("grass").join("zig").join(name)] {
        if cand.exists() {
            return Some(cand.to_string_lossy().to_string());
        }
    }
    None
}

fn exe_name(base: String) -> String {
    if cfg!(windows) && !base.to_lowercase().ends_with(".exe") { format!("{}.exe", base) } else { base }
}

fn build(path: &str, out: &str) -> Result<(), String> {
    let c = compile_to_c(path)?;
    let cfile = format!("{}.c", out);
    std::fs::write(&cfile, c).map_err(|e| e.to_string())?;
    // C backend: $CC, else the zig bundled next to grass (zig/zig[.exe]), else system cc
    let (prog, mut args): (String, Vec<String>) = match std::env::var("CC") {
        Ok(cc) if !cc.is_empty() => (cc, vec![]),
        _ => match bundled_zig() {
            Some(z) => (z, vec!["cc".into()]),
            None => ("cc".into(), vec![]),
        },
    };
    args.extend(["-O2", "-std=c11", "-w", "-o", out, &cfile].iter().map(|s| s.to_string()));
    let st = Command::new(&prog)
        .args(&args)
        .status()
        .map_err(|e| format!("cannot run the C backend '{}': {} (install a C compiler, or keep the zig folder next to grass)", prog, e))?;
    let _ = std::fs::remove_file(&cfile);
    let _ = std::fs::remove_file(format!("{}.pdb", out.trim_end_matches(".exe")));
    if !st.success() {
        return Err("C compiler failed (this is a grass0 bug, please report)".into());
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && (args[1] == "version" || args[1] == "--version") {
        println!("grass {} (stage-0 bootstrap compiler)", VERSION);
        return;
    }
    if args.len() < 3 {
        eprintln!("{}", USAGE);
        exit(2);
    }
    let (cmd, file) = (args[1].as_str(), args[2].as_str());
    let stem = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or("a.out").to_string();
    let result = match cmd {
        "check" => compile_to_c(file).map(|_| println!("ok: {}", file)),
        "emit-c" => compile_to_c(file).map(|c| print!("{}", c)),
        "build" => {
            let out = exe_name(if args.len() >= 5 && args[3] == "-o" { args[4].clone() } else { stem });
            build(file, &out).map(|_| println!("built {}", out))
        }
        "run" => {
            let out = std::env::temp_dir().join(format!("grass0_{}", stem));
            let out = exe_name(out.to_string_lossy().to_string());
            build(file, &out).and_then(|_| {
                let st = Command::new(&out).status().map_err(|e| e.to_string())?;
                exit(st.code().unwrap_or(1));
            })
        }
        _ => {
            eprintln!("{}", USAGE);
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
