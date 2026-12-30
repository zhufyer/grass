// Grass stage-0 checker + C code generator.
// Checks types, mutability, names, unused variables and match coverage;
// any error stops compilation (no C is produced).
use crate::ast::*;
use crate::parser::parse_embedded;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

type R<T> = Result<T, String>;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Var,   // made with `x = 1`, can change
    Fix,   // made with `fix x = 1`, never changes
    Param, // function parameter
    Loop,  // loop variable
    SelfV, // self
    Input, // `input` inside `on console.enter`
}

#[derive(Clone)]
struct Var {
    ty: Type,
    kind: Kind,
    mutable: bool,
    is_ptr: bool, // `mut self` is passed as a pointer
    used: bool,
    line: usize,
}

struct Sig {
    params: Vec<Type>,
    ret: Type,
    recv_mut: Option<bool>,
}

pub struct Gen<'a> {
    prog: &'a Program,
    file: String,
    structs: HashMap<String, &'a StructDef>,
    enums: HashMap<String, &'a EnumDef>,
    funcs: HashMap<String, Sig>,
    methods: HashMap<(String, String), Sig>,
    script_vars: HashSet<String>,
    in_script: bool,
    scopes: Vec<HashMap<String, Var>>,
    ret: Type,
    loop_depth: usize,
    tmp: usize,
    out: String,
    indent: usize,
    opts: RefCell<BTreeMap<String, Type>>,
}

const RUNTIME: &str = r#"#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include <stdlib.h>
#include <stdarg.h>
#include <time.h>

static int gr_argc; static char** gr_argv;
static void gr_panic(const char* m, int line) { fflush(stdout); fprintf(stderr, "grass panic at line %d: %s\n", line, m); exit(101); }
static void* gr_alloc(size_t n) { void* p = malloc(n ? n : 1); if (!p) gr_panic("out of memory", 0); return p; }
static int64_t gr_div(int64_t a, int64_t b, int line) { if (b == 0) gr_panic("division by zero", line); return a / b; }
static int64_t gr_mod(int64_t a, int64_t b, int line) { if (b == 0) gr_panic("division by zero", line); return a % b; }
static const char* gr_fmt(const char* f, ...) {
    va_list ap; va_start(ap, f); int n = vsnprintf(NULL, 0, f, ap); va_end(ap);
    char* r = gr_alloc((size_t)n + 1); va_start(ap, f); vsnprintf(r, (size_t)n + 1, f, ap); va_end(ap); return r;
}
static const char* gr_concat(const char* a, const char* b) {
    size_t x = strlen(a), y = strlen(b); char* r = gr_alloc(x + y + 1);
    memcpy(r, a, x); memcpy(r + x, b, y + 1); return r;
}
static int64_t gr_str_byte(const char* s, int64_t i, int line) {
    int64_t n = (int64_t)strlen(s);
    if (i < 0 || i >= n) { char m[96]; snprintf(m, 96, "byte %lld is outside the text (length %lld)", (long long)i, (long long)n); gr_panic(m, line); }
    return (unsigned char)s[i];
}
static const char* gr_str_slice(const char* s, int64_t a, int64_t b, int line) {
    int64_t n = (int64_t)strlen(s);
    if (a < 0 || b < a || b > n) { char m[128]; snprintf(m, 128, "slice %lld..%lld is outside the text (length %lld)", (long long)a, (long long)b, (long long)n); gr_panic(m, line); }
    char* r = gr_alloc((size_t)(b - a) + 1); memcpy(r, s + a, (size_t)(b - a)); r[b - a] = 0; return r;
}
static const char* gr_char(int64_t c, int line) {
    if (c < 0 || c > 255) gr_panic("char() needs a byte 0..255", line);
    char* r = gr_alloc(2); r[0] = (char)c; r[1] = 0; return r;
}
static int64_t gr_parse_int(const char* s, int line) {
    char* e; long long v = strtoll(s, &e, 10);
    if (e == s || *e) { gr_panic(gr_fmt("'%s' is not a whole number", s), line); }
    return v;
}
static const char* gr_read_file(const char* p, int line) {
    FILE* f = fopen(p, "rb"); if (!f) gr_panic(gr_fmt("cannot open file '%s'", p), line);
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
    char* r = gr_alloc((size_t)n + 1); size_t got = fread(r, 1, (size_t)n, f); r[got] = 0; fclose(f); return r;
}
static void gr_write_file(const char* p, const char* s, int line) {
    FILE* f = fopen(p, "wb"); if (!f) gr_panic(gr_fmt("cannot write file '%s'", p), line);
    fputs(s, f); fclose(f);
}
static const char* gr_readline(void) {
    fflush(stdout);
    size_t cap = 64, n = 0; char* r = gr_alloc(cap); int c;
    while ((c = getchar()) != EOF && c != '\n') { if (n + 1 >= cap) { cap *= 2; r = realloc(r, cap); if (!r) gr_panic("out of memory", 0); } r[n++] = (char)c; }
    if (c == EOF && n == 0) { free(r); return NULL; }
    if (n > 0 && r[n - 1] == '\r') n--;
    r[n] = 0; return r;
}
static const char* gr_console_read(void) { const char* l = gr_readline(); return l ? l : ""; }
typedef struct gr_vec { char* data; int64_t len, cap, esz; } gr_vec;
static gr_vec* gr_vec_new(int64_t esz) { gr_vec* v = gr_alloc(sizeof(gr_vec)); v->data = NULL; v->len = 0; v->cap = 0; v->esz = esz; return v; }
static void gr_vec_push(gr_vec* v, const void* x) {
    if (v->len == v->cap) { v->cap = v->cap ? v->cap * 2 : 8; v->data = realloc(v->data, (size_t)(v->cap * v->esz)); if (!v->data) gr_panic("out of memory", 0); }
    memcpy(v->data + v->len * v->esz, x, (size_t)v->esz); v->len++;
}
static gr_vec* gr_vec_from(int64_t n, int64_t esz, const void* items) {
    gr_vec* v = gr_vec_new(esz); for (int64_t i = 0; i < n; i++) gr_vec_push(v, (const char*)items + i * esz); return v;
}
static void* gr_vec_at(gr_vec* v, int64_t i, int line) {
    if (i < 0 || i >= v->len) { char m[96]; snprintf(m, 96, "index %lld is outside the list (length %lld)", (long long)i, (long long)v->len); gr_panic(m, line); }
    return v->data + i * v->esz;
}
static void* gr_vec_pop(gr_vec* v, int line) { if (v->len == 0) gr_panic("pop() on an empty list", line); v->len--; return v->data + v->len * v->esz; }
static int64_t gr_add(int64_t a, int64_t b, int line) { int64_t r; if (__builtin_add_overflow(a, b, &r)) gr_panic("number too big (overflow in +)", line); return r; }
static int64_t gr_sub(int64_t a, int64_t b, int line) { int64_t r; if (__builtin_sub_overflow(a, b, &r)) gr_panic("number too big (overflow in -)", line); return r; }
static int64_t gr_mul(int64_t a, int64_t b, int line) { int64_t r; if (__builtin_mul_overflow(a, b, &r)) gr_panic("number too big (overflow in *)", line); return r; }
static int64_t gr_shl(int64_t a, int64_t b, int line) { if (b < 0 || b > 63) gr_panic("shift must be 0..63", line); return (int64_t)((uint64_t)a << b); }
static int64_t gr_shr(int64_t a, int64_t b, int line) { if (b < 0 || b > 63) gr_panic("shift must be 0..63", line); return a >> b; }
typedef struct gr_Message { const char* text; const char* sender; } gr_Message;
static const char* gr_console_user(void) { const char* u = getenv("USER"); return u && *u ? u : "console"; }
static bool gr_file_exists(const char* p) { FILE* f = fopen(p, "rb"); if (!f) return false; fclose(f); return true; }
static void gr_append_file(const char* p, const char* s, int line) {
    FILE* f = fopen(p, "ab"); if (!f) gr_panic(gr_fmt("cannot write file '%s'", p), line);
    fputs(s, f); fclose(f);
}
static uint64_t gr_rng_state = 0;
static int64_t gr_random(int64_t a, int64_t b, int line) {
    if (b < a) gr_panic("random(a, b) needs a <= b", line);
    if (gr_rng_state == 0) gr_rng_state = (uint64_t)time(NULL) * 6364136223846793005ULL + (uint64_t)clock() + 1442695040888963407ULL;
    gr_rng_state ^= gr_rng_state << 13; gr_rng_state ^= gr_rng_state >> 7; gr_rng_state ^= gr_rng_state << 17;
    return a + (int64_t)(gr_rng_state % (uint64_t)(b - a + 1));
}
static gr_vec* gr_args(void) { gr_vec* v = gr_vec_new(sizeof(const char*)); for (int i = 1; i < gr_argc; i++) { const char* a = gr_argv[i]; gr_vec_push(v, &a); } return v; }

"#;

fn cty(t: &Type) -> String {
    match t {
        Type::I64 => "int64_t".into(),
        Type::I32 => "int32_t".into(),
        Type::F64 => "double".into(),
        Type::Bool => "bool".into(),
        Type::Str => "const char*".into(),
        Type::Void => "void".into(),
        Type::Named(n) => format!("gr_{}", n),
        Type::Vec(_) => "gr_vec*".into(),
        Type::Opt(t) => format!("gr_opt_{}", mangle(t)),
    }
}

fn mangle(t: &Type) -> String {
    match t {
        Type::Named(n) => n.clone(),
        Type::Vec(i) => format!("vec_{}", mangle(i)),
        Type::Opt(i) => format!("opt_{}", mangle(i)),
        other => other.name(),
    }
}

fn c_str(s: &str) -> String {
    let mut o = String::from("\"");
    for b in s.bytes() {
        match b {
            b'"' => o.push_str("\\\""),
            b'\\' => o.push_str("\\\\"),
            b'\n' => o.push_str("\\n"),
            b'\t' => o.push_str("\\t"),
            0 => o.push_str("\\000"),
            b'?' => o.push_str("\\?"),
            32..=126 => o.push(b as char),
            _ => o.push_str(&format!("\\{:03o}", b)),
        }
    }
    o.push('"');
    o
}

fn compatible(want: &Type, got: &Type) -> bool {
    want == got || (want.is_int() && got.is_int())
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

fn closest<'b>(name: &str, cands: impl Iterator<Item = &'b String>) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    for c in cands {
        if c == name {
            continue;
        }
        let d = distance(name, c);
        let limit = if name.chars().count() <= 3 { 1 } else { 2 };
        if d <= limit && best.as_ref().map_or(true, |(bd, _)| d < *bd) {
            best = Some((d, c.clone()));
        }
    }
    best.map(|(_, c)| c)
}

impl<'a> Gen<'a> {
    pub fn new(prog: &'a Program, file: &str) -> Self {
        Gen {
            prog,
            file: file.to_string(),
            structs: HashMap::new(),
            enums: HashMap::new(),
            funcs: HashMap::new(),
            methods: HashMap::new(),
            script_vars: HashSet::new(),
            in_script: false,
            scopes: vec![],
            ret: Type::Void,
            loop_depth: 0,
            tmp: 0,
            out: String::new(),
            indent: 0,
            opts: RefCell::new(BTreeMap::new()),
        }
    }

    fn err<T>(&self, line: usize, msg: String) -> R<T> {
        Err(format!("{}:{}: error: {}", self.file, line, msg))
    }

    fn emit(&mut self, s: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn fresh(&mut self, base: &str) -> String {
        self.tmp += 1;
        format!("gr__{}{}", base, self.tmp)
    }

    fn check_type(&self, t: &Type, line: usize) -> R<()> {
        match t {
            Type::Named(n) if !self.structs.contains_key(n) && !self.enums.contains_key(n) => {
                let all: Vec<String> = self.structs.keys().chain(self.enums.keys()).cloned().collect();
                let hint = closest(n, all.iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
                self.err(line, format!("unknown type '{}'{}", n, hint))
            }
            Type::Vec(inner) => self.check_type(inner, line),
            Type::Opt(inner) => {
                if matches!(**inner, Type::Opt(_) | Type::Void) {
                    return self.err(line, format!("'{}' is not allowed; one '?' is enough", t.name()));
                }
                self.check_type(inner, line)?;
                self.opts.borrow_mut().insert(mangle(inner), (**inner).clone());
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn visible_names(&self) -> Vec<String> {
        self.scopes.iter().flat_map(|s| s.keys().cloned()).collect()
    }

    fn lookup(&self, name: &str) -> Option<&Var> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    // read a variable: marks it as used
    fn use_var(&mut self, name: &str) -> Option<Var> {
        for s in self.scopes.iter_mut().rev() {
            if let Some(v) = s.get_mut(name) {
                v.used = true;
                return Some(v.clone());
            }
        }
        None
    }

    fn unknown_var<T>(&self, name: &str, line: usize) -> R<T> {
        if !self.in_script && self.script_vars.contains(name) {
            return self.err(line, format!("'{}' lives outside this function, so the function can't see it. Pass it in as a parameter", name));
        }
        let hint = closest(name, self.visible_names().iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
        self.err(line, format!("unknown variable '{}'{}", name, hint))
    }

    fn declare(&mut self, name: &str, v: Var, line: usize) -> R<()> {
        if self.lookup(name).is_some() {
            return self.err(line, format!("'{}' is already defined; shadowing is not allowed in Grass", name));
        }
        if self.structs.contains_key(name) || self.enums.contains_key(name) || name == "console" {
            return self.err(line, format!("'{}' is already the name of a type; pick another name", name));
        }
        self.scopes.last_mut().unwrap().insert(name.to_string(), v);
        Ok(())
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    // closing a scope: every variable made here must have been read
    fn pop_scope(&mut self) -> R<()> {
        let s = self.scopes.pop().unwrap();
        let mut unused: Vec<(&String, &Var)> = s
            .iter()
            .filter(|(n, v)| !v.used && matches!(v.kind, Kind::Var | Kind::Fix) && !n.starts_with('_'))
            .collect();
        unused.sort_by_key(|(_, v)| v.line);
        for (n, v) in unused.iter() {
            let mut names = self.visible_names();
            names.extend(s.keys().cloned());
            match closest(n, names.iter()) {
                Some(c) => {
                    return self.err(v.line, format!("'{}' is made here but its value is never used. Did you mean '{}'? (a typo makes a new variable)", n, c));
                }
                None => eprintln!("{}:{}: warning: '{}' is made but never used", self.file, v.line, n),
            }
        }
        Ok(())
    }

    pub fn generate(mut self) -> R<String> {
        // 1. collect types
        for e in &self.prog.enums {
            if self.enums.insert(e.name.clone(), e).is_some() {
                return self.err(e.line, format!("enum '{}' defined twice", e.name));
            }
            if e.variants.is_empty() {
                return self.err(e.line, format!("enum '{}' needs at least one case", e.name));
            }
            for (i, v) in e.variants.iter().enumerate() {
                if e.variants[..i].contains(v) {
                    return self.err(e.line, format!("case '{}' appears twice in enum '{}'", v, e.name));
                }
            }
        }
        let msg: &'static StructDef = Box::leak(Box::new(StructDef {
            name: "Message".into(),
            fields: vec![
                Field { name: "text".into(), ty: Type::Str, default: None },
                Field { name: "sender".into(), ty: Type::Str, default: None },
            ],
            line: 0,
        }));
        self.structs.insert("Message".into(), msg);
        for s in &self.prog.structs {
            if self.enums.contains_key(&s.name) || self.structs.insert(s.name.clone(), s).is_some() {
                return self.err(s.line, format!("type '{}' defined twice", s.name));
            }
        }
        for s in &self.prog.structs {
            let mut seen = Vec::new();
            for f in &s.fields {
                self.check_type(&f.ty, s.line)?;
                if f.ty == Type::Named(s.name.clone()) {
                    return self.err(s.line, format!("struct '{}' cannot contain itself (use Vec[{}] for a list of them)", s.name, s.name));
                }
                if matches!(f.ty, Type::Opt(_)) {
                    return self.err(s.line, format!("field '{}': optional (?) fields come in a later version; use a default value", f.name));
                }
                if seen.contains(&f.name) {
                    return self.err(s.line, format!("field '{}' defined twice", f.name));
                }
                seen.push(f.name.clone());
            }
        }
        // 2. script mode: top-level statements become main
        let script_main;
        let mut funcs: Vec<&Func> = self.prog.funcs.iter().collect();
        if !self.prog.script.is_empty() {
            if self.prog.funcs.iter().any(|f| f.name == "main" && f.recv.is_none()) {
                let l = stmt_line(&self.prog.script[0]);
                return self.err(l, "this file has code outside functions AND a 'fn main'; choose one".into());
            }
            for st in &self.prog.script {
                match st {
                    Stmt::Let { name, .. } => {
                        self.script_vars.insert(name.clone());
                    }
                    Stmt::Assign { target: Expr::Var(n, _), op: None, .. } => {
                        self.script_vars.insert(n.clone());
                    }
                    _ => {}
                }
            }
            script_main = Func { name: "main".into(), recv: None, params: vec![], ret: Type::Void, body: self.prog.script.clone(), line: 1 };
            funcs.push(&script_main);
        }
        // 3. collect function signatures
        const BUILTINS: &[&str] = &["print", "str", "int", "float", "char", "read_file", "write_file", "append_file", "file_exists", "random", "args", "exit", "panic"];
        for f in &funcs {
            for p in &f.params {
                self.check_type(&p.ty, f.line)?;
            }
            self.check_type(&f.ret, f.line)?;
            let sig = Sig {
                params: f.params.iter().map(|p| p.ty.clone()).collect(),
                ret: f.ret.clone(),
                recv_mut: f.recv.as_ref().map(|r| r.1),
            };
            let dup = match &f.recv {
                Some((s, _)) => {
                    if !self.structs.contains_key(s) && !self.enums.contains_key(s) {
                        return self.err(f.line, format!("impl for unknown type '{}'", s));
                    }
                    self.methods.insert((s.clone(), f.name.clone()), sig).is_some()
                }
                None => {
                    if BUILTINS.contains(&f.name.as_str()) {
                        return self.err(f.line, format!("'{}' is a built-in function; pick another name", f.name));
                    }
                    self.funcs.insert(f.name.clone(), sig).is_some()
                }
            };
            if dup {
                return self.err(f.line, format!("function '{}' defined twice", f.name));
            }
        }
        match self.funcs.get("main") {
            None => return self.err(1, "nothing to run: write some code at the top of the file, or a 'fn main()'".into()),
            Some(m) if !m.params.is_empty() || m.ret != Type::Void => {
                return self.err(1, "'main' must take no parameters and return nothing".into())
            }
            _ => {}
        }

        self.out.push_str("// Generated by grass0 (Grass stage-0 compiler). Do not edit.\n");
        self.out.push_str(RUNTIME);

        // enums: int tags + names for printing
        for e in &self.prog.enums {
            let tags: Vec<String> = e.variants.iter().map(|v| format!("gr_{}_{}", e.name, v)).collect();
            let names: Vec<String> = e.variants.iter().map(|v| c_str(v)).collect();
            self.out.push_str(&format!("typedef int64_t gr_{};\nenum {{ {} }};\n", e.name, tags.join(", ")));
            self.out.push_str(&format!("static const char* gr_{}__names[] = {{ {} }};\n\n", e.name, names.join(", ")));
        }
        // struct definitions in dependency order
        let mut done: Vec<String> = Vec::new();
        let names: Vec<String> = self.prog.structs.iter().map(|s| s.name.clone()).collect();
        for n in &names {
            self.emit_struct(n, &mut done, &mut Vec::new())?;
        }
        self.out.push_str("/*GR_OPT_DEFS*/\n");
        // prototypes
        let protos: Vec<String> = funcs.iter().map(|f| self.proto(f)).collect();
        for p in protos {
            self.out.push_str(&format!("{};\n", p));
        }
        self.out.push('\n');
        for f in &funcs {
            self.in_script = !self.prog.script.is_empty() && f.name == "main" && f.recv.is_none();
            self.func(f)?;
        }
        self.out.push_str("int main(int argc, char** argv) { gr_argc = argc; gr_argv = argv; gr_main(); return 0; }\n");
        let mut defs = String::new();
        for (m, t) in self.opts.borrow().iter() {
            let c = cty(t);
            defs.push_str(&format!("typedef struct gr_opt_{m} {{ bool ok; {c} v; }} gr_opt_{m};\n", m = m, c = c));
            defs.push_str(&format!("static {c} gr_opt_{m}_or(gr_opt_{m} o, {c} d) {{ return o.ok ? o.v : d; }}\n", m = m, c = c));
        }
        let out = self.out.replacen("/*GR_OPT_DEFS*/\n", &defs, 1);
        Ok(out)
    }

    fn emit_struct(&mut self, n: &str, done: &mut Vec<String>, stack: &mut Vec<String>) -> R<()> {
        if done.iter().any(|d| d == n) {
            return Ok(());
        }
        let s = self.structs[n];
        if stack.iter().any(|d| d == n) {
            return self.err(s.line, format!("struct '{}' contains itself through other structs", n));
        }
        stack.push(n.to_string());
        for f in &s.fields {
            if let Type::Named(dep) = &f.ty {
                if self.structs.contains_key(dep) {
                    self.emit_struct(dep, done, stack)?;
                }
            }
        }
        stack.pop();
        let mut o = format!("typedef struct gr_{} {{\n", n);
        for f in &s.fields {
            o.push_str(&format!("    {} {};\n", cty(&f.ty), f.name));
        }
        o.push_str(&format!("}} gr_{};\n\n", n));
        self.out.push_str(&o);
        done.push(n.to_string());
        Ok(())
    }

    fn cname(f: &Func) -> String {
        match &f.recv {
            Some((s, _)) => format!("gr_{}_{}", s, f.name),
            None => format!("gr_{}", f.name),
        }
    }

    fn proto(&self, f: &Func) -> String {
        let mut ps = Vec::new();
        if let Some((s, m)) = &f.recv {
            ps.push(if *m { format!("gr_{}* self", s) } else { format!("gr_{} self", s) });
        }
        for p in &f.params {
            ps.push(format!("{} {}", cty(&p.ty), p.name));
        }
        if ps.is_empty() {
            ps.push("void".into());
        }
        format!("{} {}({})", cty(&f.ret), Self::cname(f), ps.join(", "))
    }

    fn func(&mut self, f: &Func) -> R<()> {
        let p = self.proto(f);
        self.out.push_str(&format!("{} {{\n", p));
        self.scopes = vec![HashMap::new()];
        self.ret = f.ret.clone();
        self.indent = 1;
        if let Some((s, m)) = &f.recv {
            self.declare("self", Var { ty: Type::Named(s.clone()), kind: Kind::SelfV, mutable: *m, is_ptr: *m, used: true, line: f.line }, f.line)?;
        }
        for p in &f.params {
            self.declare(&p.name, Var { ty: p.ty.clone(), kind: Kind::Param, mutable: false, is_ptr: false, used: true, line: f.line }, f.line)?;
        }
        let n = f.body.len();
        for (i, st) in f.body.iter().enumerate() {
            if i + 1 == n && f.ret != Type::Void {
                self.tail(st)?;
            } else {
                self.stmt(st)?;
            }
        }
        if f.ret != Type::Void && !Self::always_returns(&f.body) {
            return self.err(f.line, format!("function '{}' must return a {} on every path", f.name, f.ret.name()));
        }
        self.pop_scope()?;
        self.out.push_str("}\n\n");
        Ok(())
    }

    fn always_exits(b: &[Stmt]) -> bool {
        match b.last() {
            Some(Stmt::Return(..)) | Some(Stmt::Break(_)) | Some(Stmt::Continue(_)) => true,
            Some(Stmt::Expr(Expr::Call(n, _, _))) => n == "exit" || n == "panic",
            Some(Stmt::If { then, els: Some(e), .. }) => Self::always_exits(then) && Self::always_exits(e),
            _ => false,
        }
    }

    fn always_returns(b: &[Stmt]) -> bool {
        match b.last() {
            Some(Stmt::Return(..)) | Some(Stmt::Expr(_)) => true,
            Some(Stmt::If { then, els: Some(e), .. }) => Self::always_returns(then) && Self::always_returns(e),
            Some(Stmt::Match { arms, .. }) => !arms.is_empty() && arms.iter().all(|(_, b)| Self::always_returns(b)),
            _ => false,
        }
    }

    // last statement of a function with a return type: expression becomes the return value
    fn tail(&mut self, st: &Stmt) -> R<()> {
        match st {
            Stmt::Expr(e) => {
                let want = self.ret.clone();
                let (c, t) = self.typed(e, Some(&want))?;
                if !compatible(&self.ret, &t) {
                    return self.err(e.line(), format!("expected to return {}, found {}", self.ret.name(), t.name()));
                }
                self.emit(&format!("return {};", c));
                Ok(())
            }
            Stmt::If { cond, then, els: Some(els), line } => {
                let c = self.cond(cond, *line)?;
                self.emit(&format!("if ({}) {{", c));
                self.body(then, true)?;
                self.emit("} else {");
                self.body(els, true)?;
                self.emit("}");
                Ok(())
            }
            Stmt::Match { subject, arms, line } => self.match_stmt(subject, arms, *line, true),
            other => self.stmt(other),
        }
    }

    // a `{ ... }` block; `tail` = its last statement is the function's value
    fn body(&mut self, b: &[Stmt], tail: bool) -> R<()> {
        self.indent += 1;
        self.push_scope();
        let n = b.len();
        for (i, s) in b.iter().enumerate() {
            if tail && i + 1 == n {
                self.tail(s)?;
            } else {
                self.stmt(s)?;
            }
        }
        self.pop_scope()?;
        self.indent -= 1;
        Ok(())
    }

    fn cond(&mut self, e: &Expr, line: usize) -> R<String> {
        let (c, t) = self.expr(e)?;
        if t != Type::Bool {
            return self.err(line, format!("condition must be bool (true/false), found {}", t.name()));
        }
        Ok(c)
    }

    fn declare_var(&mut self, name: &str, mutable: bool, ty: &Option<Type>, init: &Expr, line: usize) -> R<()> {
        let (c, t) = self.typed(init, ty.as_ref())?;
        if t == Type::Void {
            return self.err(line, "cannot store the result of a function that returns nothing".into());
        }
        let ty = match ty {
            Some(want) => {
                self.check_type(want, line)?;
                if !compatible(want, &t) {
                    return self.err(line, format!("'{}' is declared {} but the value is {}", name, want.name(), t.name()));
                }
                want.clone()
            }
            None => t,
        };
        let kind = if mutable { Kind::Var } else { Kind::Fix };
        self.declare(name, Var { ty: ty.clone(), kind, mutable, is_ptr: false, used: false, line }, line)?;
        let q = if mutable { "" } else { "const " };
        self.emit(&format!("{}{} {} = {};", q, cty(&ty), name, c));
        Ok(())
    }

    fn stmt(&mut self, st: &Stmt) -> R<()> {
        match st {
            Stmt::Let { name, mutable, ty, init, line } => self.declare_var(name, *mutable, ty, init, *line)?,
            Stmt::Assign { target: Expr::Var(n, _), op: None, value, line } if self.lookup(n).is_none() => {
                // first `x = ...` makes the variable
                self.declare_var(n, true, &None, value, *line)?;
            }
            Stmt::Assign { target, op: None, value, line }
                if root_var(target).as_deref() == Some("console") && self.lookup("console").is_none() && matches!(target, Expr::Field(..)) =>
            {
                // `console.write = '...'` / `console.write.server = '...'` writes a line
                let path = field_path(target);
                if path.get(1).map(|s| s.as_str()) != Some("write") {
                    return self.err(*line, format!("console.{} cannot be set; to write text use  console.write = '...'", path[1..].join(".")));
                }
                let (c, _) = self.print(std::slice::from_ref(value), *line)?;
                self.emit(&format!("{};", c));
            }
            Stmt::Assign { target, op, value, line } => {
                let (tc, tt) = self.place(target, *line, op.is_some())?;
                let (vc, vt) = self.typed(value, Some(&tt))?;
                if !compatible(&tt, &vt) {
                    return self.err(*line, format!("cannot put a {} into a {}", vt.name(), tt.name()));
                }
                match op {
                    None => self.emit(&format!("{} = {};", tc, vc)),
                    Some(o) => {
                        let (c, _) = self.arith(o, &tc, &tt, &vc, &vt, *line)?;
                        self.emit(&format!("{} = {};", tc, c));
                    }
                }
            }
            Stmt::Expr(e) => {
                if !matches!(e, Expr::Call(..) | Expr::Method(..)) {
                    return self.err(e.line(), "this expression does nothing; its value is unused".into());
                }
                let (c, _) = self.expr(e)?;
                self.emit(&format!("{};", c));
            }
            Stmt::If { cond, then, els, line } => {
                let c = self.cond(cond, *line)?;
                self.emit(&format!("if ({}) {{", c));
                self.body(then, false)?;
                if let Some(e) = els {
                    self.emit("} else {");
                    self.body(e, false)?;
                }
                self.emit("}");
            }
            Stmt::While { cond, body, line } => {
                let c = self.cond(cond, *line)?;
                self.emit(&format!("while ({}) {{", c));
                self.loop_depth += 1;
                self.body(body, false)?;
                self.loop_depth -= 1;
                self.emit("}");
            }
            Stmt::For { var, start, end, body, line } => {
                let (sc, st) = self.expr(start)?;
                let (ec, et) = self.expr(end)?;
                if !st.is_int() || !et.is_int() {
                    return self.err(*line, "range bounds must be whole numbers".into());
                }
                self.push_scope();
                self.declare(var, Var { ty: Type::I64, kind: Kind::Loop, mutable: false, is_ptr: false, used: true, line: *line }, *line)?;
                self.emit(&format!("for (int64_t {v} = {s}, {v}__end = {e}; {v} < {v}__end; {v}++) {{", v = var, s = sc, e = ec));
                self.loop_depth += 1;
                self.body(body, false)?;
                self.loop_depth -= 1;
                self.emit("}");
                self.pop_scope()?;
            }
            Stmt::ForEach { var, iter, body, line } => {
                let (ic, it) = self.expr(iter)?;
                let elem = match it {
                    Type::Vec(t) => *t,
                    t => return self.err(*line, format!("'for {} in ...' needs a list (Vec) or a range a..b, found {}", var, t.name())),
                };
                let v = self.fresh("v");
                let i = self.fresh("i");
                self.emit("{");
                self.indent += 1;
                self.emit(&format!("gr_vec* {} = {};", v, ic));
                self.emit(&format!("for (int64_t {i} = 0; {i} < {v}->len; {i}++) {{", i = i, v = v));
                self.indent += 1;
                self.push_scope();
                self.declare(var, Var { ty: elem.clone(), kind: Kind::Loop, mutable: false, is_ptr: false, used: true, line: *line }, *line)?;
                self.emit(&format!("const {t} {x} = *({t}*)gr_vec_at({v}, {i}, {l});", t = cty(&elem), x = var, v = v, i = i, l = line));
                self.indent -= 1;
                self.loop_depth += 1;
                self.body(body, false)?;
                self.loop_depth -= 1;
                self.pop_scope()?;
                self.emit("}");
                self.indent -= 1;
                self.emit("}");
            }
            Stmt::Match { subject, arms, line } => self.match_stmt(subject, arms, *line, false)?,
            Stmt::Unwrap { name, value, els, line } => {
                if self.lookup(name).is_some() {
                    return self.err(*line, format!("'{}' already exists; '... else {{ }}' makes a new variable", name));
                }
                let (c, t) = self.expr(value)?;
                let inner = match t {
                    Type::Opt(i) => *i,
                    t => return self.err(*line, format!("'else' here is for maybe-values (T?), but this is always a {}", t.name())),
                };
                if !Self::always_exits(els) {
                    return self.err(*line, "the 'else' block must leave: end it with return, break, continue, exit() or panic()".into());
                }
                let tmp = self.fresh("o");
                self.emit(&format!("const {} {} = {};", cty(&Type::Opt(Box::new(inner.clone()))), tmp, c));
                self.emit(&format!("if (!{}.ok) {{", tmp));
                self.body(els, false)?;
                self.emit("}");
                self.declare(name, Var { ty: inner.clone(), kind: Kind::Var, mutable: true, is_ptr: false, used: false, line: *line }, *line)?;
                self.emit(&format!("{} {} = {}.v;", cty(&inner), name, tmp));
            }
            Stmt::CallBlock { call, body, line } => {
                // `uuid(username) { ... c ... }`: run the block with the answer as `c`
                // (if the answer is a maybe-value, the block runs only when there is one)
                if self.lookup("c").is_some() {
                    return self.err(*line, "a call-block names its answer 'c', but 'c' already exists here".into());
                }
                let (cc, ct) = self.expr(call)?;
                if ct == Type::Void {
                    return self.err(*line, "this function gives back nothing, so its block has no 'c' to use".into());
                }
                let tmp = self.fresh("c");
                self.emit("{");
                self.indent += 1;
                self.emit(&format!("const {} {} = {};", cty(&ct), tmp, cc));
                let inner = match &ct {
                    Type::Opt(i) => {
                        self.emit(&format!("if ({}.ok) {{", tmp));
                        (**i).clone()
                    }
                    _ => {
                        self.emit("{");
                        ct.clone()
                    }
                };
                self.push_scope();
                self.declare("c", Var { ty: inner.clone(), kind: Kind::Input, mutable: false, is_ptr: false, used: true, line: *line }, *line)?;
                let val = if matches!(ct, Type::Opt(_)) { format!("{}.v", tmp) } else { tmp.clone() };
                self.emit(&format!("    const {} c = {};", cty(&inner), val));
                self.body(body, false)?;
                self.pop_scope()?;
                self.emit("}");
                self.indent -= 1;
                self.emit("}");
            }
            Stmt::On { event, body, line } if matches!(event, Expr::Method(..)) => {
                let (ok, var) = match event {
                    Expr::Method(o, f, a, _) if matches!(&**o, Expr::Var(c, _) if c == "console") && f == "enter" && a.len() == 1 => match &a[0] {
                        Expr::Var(v, _) => (true, v.clone()),
                        _ => (false, String::new()),
                    },
                    _ => (false, String::new()),
                };
                if !ok {
                    return self.err(*line, "write it as: on console.enter (msg) { ... }".into());
                }
                self.emit("{");
                self.indent += 1;
                self.emit("const char* gr__line;");
                self.emit("while ((gr__line = gr_readline()) != NULL) {");
                self.push_scope();
                self.declare(&var, Var { ty: Type::Named("Message".into()), kind: Kind::Input, mutable: false, is_ptr: false, used: true, line: *line }, *line)?;
                self.emit(&format!("    const gr_Message {} = {{ .text = gr__line, .sender = gr_console_user() }};", var));
                self.loop_depth += 1;
                self.body(body, false)?;
                self.loop_depth -= 1;
                self.pop_scope()?;
                self.emit("}");
                self.indent -= 1;
                self.emit("}");
            }
            Stmt::On { event, body, line } => {
                let ok = matches!(event, Expr::Field(o, f, _) if matches!(&**o, Expr::Var(c, _) if c == "console") && f == "enter");
                if !ok {
                    return self.err(*line, "Grass 0.1 knows one event block: 'console.enter { ... }'".into());
                }
                self.emit("{");
                self.indent += 1;
                self.emit("const char* input;");
                self.emit("while ((input = gr_readline()) != NULL) {");
                self.push_scope();
                self.declare("input", Var { ty: Type::Str, kind: Kind::Input, mutable: false, is_ptr: false, used: true, line: *line }, *line)?;
                self.loop_depth += 1;
                self.body(body, false)?;
                self.loop_depth -= 1;
                self.pop_scope()?;
                self.emit("}");
                self.indent -= 1;
                self.emit("}");
            }
            Stmt::Return(e, line) => match e {
                None => {
                    if self.ret != Type::Void {
                        return self.err(*line, format!("must return a {}", self.ret.name()));
                    }
                    self.emit("return;");
                }
                Some(e) => {
                    let want = self.ret.clone();
                    let (c, t) = self.typed(e, Some(&want))?;
                    if self.ret == Type::Void {
                        return self.err(*line, "this function returns nothing".into());
                    }
                    if !compatible(&self.ret, &t) {
                        return self.err(*line, format!("expected to return {}, found {}", self.ret.name(), t.name()));
                    }
                    self.emit(&format!("return {};", c));
                }
            },
            Stmt::Break(line) | Stmt::Continue(line) => {
                if self.loop_depth == 0 {
                    return self.err(*line, "break/continue outside a loop".into());
                }
                self.emit(if matches!(st, Stmt::Break(_)) { "break;" } else { "continue;" });
            }
        }
        Ok(())
    }

    fn match_stmt(&mut self, subject: &Expr, arms: &[(Pattern, Vec<Stmt>)], line: usize, tail: bool) -> R<()> {
        let (sc, st) = self.expr(subject)?;
        let en = match &st {
            Type::Named(n) if self.enums.contains_key(n) => Some(self.enums[n]),
            Type::I64 | Type::I32 | Type::Str => None,
            t => return self.err(line, format!("match works on numbers, text and enums, not {}", t.name())),
        };
        // coverage and duplicate checks
        let mut seen: Vec<String> = Vec::new();
        let mut has_wild = false;
        let mut conds = Vec::new();
        let m = self.fresh("m");
        for (i, (p, _)) in arms.iter().enumerate() {
            if has_wild {
                return self.err(line, "arms after '_' can never run; put '_' last".into());
            }
            let (key, c) = match (p, &en) {
                (Pattern::Wild, _) => {
                    has_wild = true;
                    if i + 1 != arms.len() {
                        return self.err(line, "arms after '_' can never run; put '_' last".into());
                    }
                    ("_".to_string(), String::new())
                }
                (Pattern::Variant(q, v), Some(e)) => {
                    if let Some(q) = q {
                        if q != &e.name {
                            return self.err(line, format!("'{}.{}' is not a {}", q, v, e.name));
                        }
                    }
                    if !e.variants.contains(v) {
                        let hint = closest(v, e.variants.iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
                        return self.err(line, format!("'{}' has no case '{}'{}", e.name, v, hint));
                    }
                    (v.clone(), format!("{} == gr_{}_{}", m, e.name, v))
                }
                (Pattern::Int(n), None) if st.is_int() => (n.to_string(), format!("{} == INT64_C({})", m, n)),
                (Pattern::Str(s), None) if st == Type::Str => (format!("\"{}\"", s), format!("strcmp({}, {}) == 0", m, c_str(s))),
                _ => return self.err(line, format!("this pattern does not fit a {}", st.name())),
            };
            if seen.contains(&key) {
                return self.err(line, format!("the case {} appears twice in this match", key));
            }
            seen.push(key);
            conds.push(c);
        }
        if !has_wild {
            match en {
                Some(e) => {
                    let missing: Vec<String> = e.variants.iter().filter(|v| !seen.contains(v)).cloned().collect();
                    if !missing.is_empty() {
                        return self.err(line, format!("match is missing: {} (add them, or '_' for the rest)", missing.join(", ")));
                    }
                }
                None => return self.err(line, "a match on numbers or text needs a '_' arm for everything else".into()),
            }
        }
        self.emit("{");
        self.indent += 1;
        self.emit(&format!("const {} {} = {};", cty(&st), m, sc));
        for (i, ((p, body), c)) in arms.iter().zip(conds.iter()).enumerate() {
            let last = i + 1 == arms.len();
            let head = if matches!(p, Pattern::Wild) || (last && !has_wild && en.is_some()) {
                if i == 0 { "{".to_string() } else { "} else {".to_string() }
            } else if i == 0 {
                format!("if ({}) {{", c)
            } else {
                format!("}} else if ({}) {{", c)
            };
            self.emit(&head);
            self.body(body, tail)?;
        }
        self.emit("}");
        self.indent -= 1;
        self.emit("}");
        Ok(())
    }

    // an assignable location; enforces mutability
    fn place(&mut self, e: &Expr, line: usize, reads: bool) -> R<(String, Type)> {
        match e {
            Expr::Var(n, _) => {
                let v = match self.lookup(n) {
                    Some(v) => v.clone(),
                    None => return self.unknown_var(n, line),
                };
                if !v.mutable || n == "self" {
                    let why = match v.kind {
                        Kind::Fix => format!("'{}' was made with 'fix', so it never changes", n),
                        Kind::Param => format!("'{}' is a parameter; make a new variable instead", n),
                        Kind::Loop => format!("'{}' is the loop variable; it changes by itself", n),
                        Kind::Input => "'input' is what the user typed; copy it into a new variable".to_string(),
                        _ => format!("'{}' cannot be replaced", n),
                    };
                    return self.err(line, format!("cannot change '{}': {}", n, why));
                }
                if reads {
                    self.use_var(n);
                }
                Ok((if v.is_ptr { format!("(*{})", n) } else { n.clone() }, v.ty))
            }
            Expr::Field(..) | Expr::Index(..) => {
                let root = root_var(e);
                match &root {
                    Some(r) => {
                        let v = self.lookup(r).cloned();
                        match v {
                            Some(v) if !v.mutable => {
                                let hint = match v.kind {
                                    Kind::SelfV => "write 'mut self' in the method".to_string(),
                                    Kind::Fix => format!("'{}' was made with 'fix'", r),
                                    _ => format!("'{}' cannot change here", r),
                                };
                                return self.err(line, format!("cannot change part of '{}': {}", r, hint));
                            }
                            None => return self.unknown_var(r, line),
                            _ => {}
                        }
                    }
                    None => return self.err(line, "can only change parts of variables".into()),
                }
                self.expr(e)
            }
            _ => self.err(line, "left side of '=' is not something you can change".into()),
        }
    }

    // expression with an expected type (lets `[]` know what list it is)
    fn typed(&mut self, e: &Expr, want: Option<&Type>) -> R<(String, Type)> {
        if let (Expr::Array(items, _), Some(Type::Vec(inner))) = (e, want) {
            if items.is_empty() {
                return Ok((format!("gr_vec_new(sizeof({}))", cty(inner)), Type::Vec(inner.clone())));
            }
        }
        if let Some(Type::Opt(inner)) = want {
            let ot = Type::Opt(inner.clone());
            self.opts.borrow_mut().insert(mangle(inner), (**inner).clone());
            if let Expr::None(_) = e {
                return Ok((format!("(({}){{ .ok = false }})", cty(&ot)), ot));
            }
            let (c, t) = self.typed(e, Some(inner))?;
            if t == ot {
                return Ok((c, t));
            }
            if compatible(inner, &t) {
                return Ok((format!("(({}){{ .ok = true, .v = {} }})", cty(&ot), c), ot));
            }
            return Ok((c, t));
        }
        self.expr(e)
    }

    fn expr(&mut self, e: &Expr) -> R<(String, Type)> {
        match e {
            Expr::Int(n) => Ok((format!("INT64_C({})", n), Type::I64)),
            Expr::Float(f) => Ok((format!("{:?}", f), Type::F64)),
            Expr::Bool(b) => Ok((b.to_string(), Type::Bool)),
            Expr::None(line) => self.err(*line, "'none' needs to know its type here, e.g.  fn find(n: str) -> User?  then  return none".into()),
            Expr::Str(s, line) => {
                if s.contains('{') || s.contains('}') {
                    let (fmt, args) = self.interp(s, *line)?;
                    if args.is_empty() {
                        return Ok((c_str(&fmt.replace("%%", "%")), Type::Str));
                    }
                    return Ok((format!("gr_fmt({}, {})", c_str(&fmt), args.join(", ")), Type::Str));
                }
                Ok((c_str(s), Type::Str))
            }
            Expr::Var(n, line) => match self.use_var(n) {
                Some(v) => Ok((if v.is_ptr { format!("(*{})", n) } else { n.clone() }, v.ty.clone())),
                None => {
                    if self.enums.contains_key(n) {
                        return self.err(*line, format!("'{}' is an enum; pick a case like {}.{}", n, n, self.enums[n].variants[0]));
                    }
                    self.unknown_var(n, *line)
                }
            },
            Expr::Unary(op, x, line) => {
                let (c, t) = self.expr(x)?;
                match op.as_str() {
                    "-" if t.is_num() => Ok((format!("(-{})", c), t)),
                    "!" if t == Type::Bool => Ok((format!("(!{})", c), t)),
                    "~" if t.is_int() => Ok((format!("(~{})", c), t)),
                    _ => self.err(*line, format!("operator '{}' cannot be used on {}", op, t.name())),
                }
            }
            Expr::Bin(op, l, r, line) => {
                let (lc, lt) = self.expr(l)?;
                let (rc, rt) = self.expr(r)?;
                let op = op.as_str();
                match op {
                    "??" => {
                        let inner = match &lt {
                            Type::Opt(i) => (**i).clone(),
                            t => return self.err(*line, format!("'??' is for maybe-values (T?), but the left side is always a {}", t.name())),
                        };
                        if !compatible(&inner, &rt) {
                            return self.err(*line, format!("'??' fallback must be a {}, found {}", inner.name(), rt.name()));
                        }
                        Ok((format!("gr_opt_{}_or({}, {})", mangle(&inner), lc, rc), inner))
                    }
                    "&&" | "||" => {
                        if lt != Type::Bool || rt != Type::Bool {
                            return self.err(*line, format!("'{}' needs true/false on both sides", op));
                        }
                        Ok((format!("({} {} {})", lc, op, rc), Type::Bool))
                    }
                    "==" | "!=" => {
                        if !compatible(&lt, &rt) {
                            return self.err(*line, format!("cannot compare {} with {}", lt.name(), rt.name()));
                        }
                        match &lt {
                            Type::Str => Ok((format!("(strcmp({}, {}) {} 0)", lc, rc, op), Type::Bool)),
                            Type::Named(n) if self.structs.contains_key(n) => self.err(*line, "structs cannot be compared with == yet; compare their fields".into()),
                            Type::Vec(_) => self.err(*line, "lists cannot be compared with == yet".into()),
                            _ => Ok((format!("({} {} {})", lc, op, rc), Type::Bool)),
                        }
                    }
                    "<" | "<=" | ">" | ">=" => {
                        if !(lt.is_num() && compatible(&lt, &rt)) {
                            return self.err(*line, format!("cannot order {} and {}", lt.name(), rt.name()));
                        }
                        Ok((format!("({} {} {})", lc, op, rc), Type::Bool))
                    }
                    "+" if lt == Type::Str || rt == Type::Str => {
                        if lt != Type::Str || rt != Type::Str {
                            let other = if lt == Type::Str { &rt } else { &lt };
                            return self.err(*line, format!("cannot add text and {}; use str(x) or \"...{{x}}...\"", other.name()));
                        }
                        Ok((format!("gr_concat({}, {})", lc, rc), Type::Str))
                    }
                    _ => self.arith(op, &lc, &lt, &rc, &rt, *line),
                }
            }
            Expr::Call(name, args, line) => {
                if let Some(r) = self.builtin(name, args, *line)? {
                    return Ok(r);
                }
                let (params, ret) = match self.funcs.get(name) {
                    Some(s) => (s.params.clone(), s.ret.clone()),
                    None => {
                        let names: Vec<String> = self.funcs.keys().cloned().collect();
                        let hint = closest(name, names.iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
                        return self.err(*line, format!("unknown function '{}'{}", name, hint));
                    }
                };
                let cs = self.args(name, &params, args, *line)?;
                Ok((format!("gr_{}({})", name, cs.join(", ")), ret))
            }
            Expr::Method(obj, name, args, line) => {
                // console.write / console.read
                if let Expr::Var(c, _) = &**obj {
                    if c == "console" && self.lookup("console").is_none() {
                        return match name.as_str() {
                            "write" | "log" => self.print(args, *line),
                            "read" => {
                                if !args.is_empty() {
                                    return self.err(*line, "console.read() takes nothing".into());
                                }
                                Ok(("gr_console_read()".into(), Type::Str))
                            }
                            _ => self.err(*line, format!("console has no '{}'; try console.write(...) or console.read()", name)),
                        };
                    }
                }
                let (oc, ot) = self.expr(obj)?;
                if ot == Type::Named("Message".into()) && name == "reply" {
                    return self.print(args, *line);
                }
                match &ot {
                    Type::Str => return self.str_method(&oc, name, args, *line),
                    Type::Vec(inner) => return self.vec_method(obj, &oc, inner, name, args, *line),
                    _ => {}
                }
                let sname = match &ot {
                    Type::Named(s) => s.clone(),
                    t => return self.err(*line, format!("{} has no methods", t.name())),
                };
                let (params, ret, rm) = match self.methods.get(&(sname.clone(), name.clone())) {
                    Some(s) => (s.params.clone(), s.ret.clone(), s.recv_mut.unwrap_or(false)),
                    None => return self.err(*line, format!("'{}' has no method '{}'", sname, name)),
                };
                let mut cs = Vec::new();
                if rm {
                    self.need_mutable(obj, name, *line)?;
                    cs.push(format!("&{}", oc));
                } else {
                    cs.push(oc);
                }
                cs.extend(self.args(name, &params, args, *line)?);
                Ok((format!("gr_{}_{}({})", sname, name, cs.join(", ")), ret))
            }
            Expr::Field(obj, f, line) => {
                // Color.Red
                if let Expr::Var(n, _) = &**obj {
                    if self.lookup(n).is_none() {
                        if let Some(en) = self.enums.get(n) {
                            if !en.variants.contains(f) {
                                let hint = closest(f, en.variants.iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
                                return self.err(*line, format!("'{}' has no case '{}'{}", n, f, hint));
                            }
                            return Ok((format!("gr_{}_{}", n, f), Type::Named(n.clone())));
                        }
                    }
                }
                let (oc, ot) = self.expr(obj)?;
                let s = match &ot {
                    Type::Named(s) if self.structs.contains_key(s) => self.structs[s],
                    t => return self.err(*line, format!("{} has no fields", t.name())),
                };
                match s.fields.iter().find(|x| &x.name == f) {
                    Some(fd) => Ok((format!("{}.{}", oc, f), fd.ty.clone())),
                    None => {
                        let names: Vec<String> = s.fields.iter().map(|x| x.name.clone()).collect();
                        let hint = closest(f, names.iter()).map(|c| format!(". Did you mean '{}'?", c)).unwrap_or_default();
                        self.err(*line, format!("'{}' has no field '{}'{}", s.name, f, hint))
                    }
                }
            }
            Expr::Index(obj, idx, line) => {
                let (oc, ot) = self.expr(obj)?;
                let (ic, it) = self.expr(idx)?;
                if !it.is_int() {
                    return self.err(*line, format!("a list index must be a whole number, found {}", it.name()));
                }
                match ot {
                    Type::Vec(inner) => Ok((format!("(*({}*)gr_vec_at({}, {}, {}))", cty(&inner), oc, ic, line), *inner)),
                    Type::Str => self.err(*line, "use s.byte(i) to read one byte of a text".into()),
                    t => self.err(*line, format!("{} is not a list", t.name())),
                }
            }
            Expr::Array(items, line) => {
                if items.is_empty() {
                    return self.err(*line, "an empty list needs a type: write  name: Vec[int] = []".into());
                }
                let mut cs = Vec::new();
                let mut elem: Option<Type> = None;
                for it in items {
                    let (c, t) = self.expr(it)?;
                    match &elem {
                        None => elem = Some(t),
                        Some(e) if compatible(e, &t) => {}
                        Some(e) => return self.err(*line, format!("all items in a list must be the same type: {} and {}", e.name(), t.name())),
                    }
                    cs.push(c);
                }
                let elem = elem.unwrap();
                let ct = cty(&elem);
                Ok((format!("gr_vec_from({}, sizeof({}), ({}[]){{ {} }})", cs.len(), ct, ct, cs.join(", ")), Type::Vec(Box::new(elem))))
            }
            Expr::StructLit(name, inits, line) => {
                let s = match self.structs.get(name) {
                    Some(s) => *s,
                    None => return self.err(*line, format!("unknown struct '{}'", name)),
                };
                for (n, _) in inits {
                    if !s.fields.iter().any(|f| &f.name == n) {
                        return self.err(*line, format!("'{}' has no field '{}'", name, n));
                    }
                    if inits.iter().filter(|(m, _)| m == n).count() > 1 {
                        return self.err(*line, format!("field '{}' given twice", n));
                    }
                }
                let mut parts = Vec::new();
                for f in &s.fields {
                    let val = match inits.iter().find(|(n, _)| n == &f.name) {
                        Some((_, v)) => v.clone(),
                        None => match &f.default {
                            Some(d) => d.clone(),
                            None => return self.err(*line, format!("missing field '{}' in {}", f.name, name)),
                        },
                    };
                    let (c, t) = self.typed(&val, Some(&f.ty))?;
                    if !compatible(&f.ty, &t) {
                        return self.err(*line, format!("field '{}' is {} but got {}", f.name, f.ty.name(), t.name()));
                    }
                    parts.push(format!(".{} = {}", f.name, c));
                }
                Ok((format!("((gr_{}){{ {} }})", name, parts.join(", ")), Type::Named(name.clone())))
            }
        }
    }

    // math: + - * / % and bit ops & | ^ << >>; whole-number math is overflow-checked
    fn arith(&self, op: &str, lc: &str, lt: &Type, rc: &str, rt: &Type, line: usize) -> R<(String, Type)> {
        if op == "+" && (*lt == Type::Str || *rt == Type::Str) {
            if *lt != Type::Str || *rt != Type::Str {
                let other = if *lt == Type::Str { rt } else { lt };
                return self.err(line, format!("cannot add text and {}; use str(x) or \"...{{x}}...\"", other.name()));
            }
            return Ok((format!("gr_concat({}, {})", lc, rc), Type::Str));
        }
        if matches!(lt, Type::Opt(_)) || matches!(rt, Type::Opt(_)) {
            return self.err(line, format!("a maybe-value ({}) might be empty, so '{}' can't use it yet; open it first with  x = value else {{ ... }}  or  value ?? 0", if matches!(lt, Type::Opt(_)) { lt.name() } else { rt.name() }, op));
        }
        if !(lt.is_num() && compatible(lt, rt)) {
            return self.err(line, format!("'{}' needs two numbers of the same kind, found {} and {}", op, lt.name(), rt.name()));
        }
        if lt.is_int() {
            let f = match op {
                "+" => "gr_add",
                "-" => "gr_sub",
                "*" => "gr_mul",
                "/" => "gr_div",
                "%" => "gr_mod",
                "<<" => "gr_shl",
                ">>" => "gr_shr",
                "&" | "|" | "^" => return Ok((format!("({} {} {})", lc, op, rc), Type::I64)),
                _ => return self.err(line, format!("unknown operator '{}'", op)),
            };
            Ok((format!("{}({}, {}, {})", f, lc, rc, line), Type::I64))
        } else {
            match op {
                "+" | "-" | "*" | "/" => Ok((format!("({} {} {})", lc, op, rc), lt.clone())),
                _ => self.err(line, format!("'{}' needs whole numbers, not {}", op, lt.name())),
            }
        }
    }

    fn need_mutable(&self, obj: &Expr, what: &str, line: usize) -> R<()> {
        match root_var(obj) {
            Some(r) => {
                let v = self.lookup(&r);
                if !v.map_or(false, |v| v.mutable) {
                    let why = match v.map(|v| v.kind) {
                        Some(Kind::Fix) => format!("'{}' was made with 'fix'", r),
                        Some(Kind::SelfV) => "write 'mut self' in the method".to_string(),
                        _ => format!("'{}' cannot change here", r),
                    };
                    return self.err(line, format!("'{}' changes '{}', but {}", what, r, why));
                }
                Ok(())
            }
            None => self.err(line, format!("'{}' needs a variable it can change", what)),
        }
    }

    fn str_method(&mut self, oc: &str, name: &str, args: &[Expr], line: usize) -> R<(String, Type)> {
        let (params, ret, call): (Vec<Type>, Type, &str) = match name {
            "len" => (vec![], Type::I64, "(int64_t)strlen"),
            "byte" => (vec![Type::I64], Type::I64, "gr_str_byte"),
            "slice" => (vec![Type::I64, Type::I64], Type::Str, "gr_str_slice"),
            "has" => (vec![Type::Str], Type::Bool, "!!strstr"),
            _ => return self.err(line, format!("text has no method '{}' (try len, byte, slice, has)", name)),
        };
        let mut cs = vec![oc.to_string()];
        cs.extend(self.args(name, &params, args, line)?);
        if name == "byte" || name == "slice" {
            cs.push(line.to_string());
        }
        Ok((format!("{}({})", call, cs.join(", ")), ret))
    }

    fn vec_method(&mut self, obj: &Expr, oc: &str, inner: &Type, name: &str, args: &[Expr], line: usize) -> R<(String, Type)> {
        let ct = cty(inner);
        match name {
            "len" => {
                self.args(name, &[], args, line)?;
                Ok((format!("({})->len", oc), Type::I64))
            }
            "push" => {
                self.need_mutable(obj, "push", line)?;
                let a = self.args(name, &[inner.clone()], args, line)?;
                Ok((format!("gr_vec_push({}, ({}[]){{ {} }})", oc, ct, a[0]), Type::Void))
            }
            "pop" => {
                self.need_mutable(obj, "pop", line)?;
                self.args(name, &[], args, line)?;
                Ok((format!("(*({}*)gr_vec_pop({}, {}))", ct, oc, line), inner.clone()))
            }
            _ => self.err(line, format!("a list has no method '{}' (try len, push, pop)", name)),
        }
    }

    fn builtin(&mut self, name: &str, args: &[Expr], line: usize) -> R<Option<(String, Type)>> {
        let one = |g: &mut Self| -> R<(String, Type)> {
            if args.len() != 1 {
                return g.err(line, format!("'{}' takes exactly one argument", name));
            }
            g.expr(&args[0])
        };
        Ok(Some(match name {
            "print" => self.print(args, line)?,
            "str" => {
                let (c, t) = one(self)?;
                match t {
                    Type::Str => (c, Type::Str),
                    Type::I64 | Type::I32 => (format!("gr_fmt(\"%lld\", (long long)({}))", c), Type::Str),
                    Type::F64 => (format!("gr_fmt(\"%g\", {})", c), Type::Str),
                    Type::Bool => (format!("(({}) ? \"true\" : \"false\")", c), Type::Str),
                    Type::Named(n) if self.enums.contains_key(&n) => (format!("gr_{}__names[{}]", n, c), Type::Str),
                    t => return self.err(line, format!("str() cannot turn a {} into text", t.name())),
                }
            }
            "int" => {
                let (c, t) = one(self)?;
                match t {
                    Type::Str => (format!("gr_parse_int({}, {})", c, line), Type::I64),
                    Type::F64 => (format!("(int64_t)({})", c), Type::I64),
                    t if t.is_int() => (c, Type::I64),
                    Type::Named(n) if self.enums.contains_key(&n) => (c, Type::I64),
                    t => return self.err(line, format!("int() cannot turn a {} into a number", t.name())),
                }
            }
            "float" => {
                let (c, t) = one(self)?;
                if !t.is_num() {
                    return self.err(line, format!("float() needs a number, found {}", t.name()));
                }
                (format!("(double)({})", c), Type::F64)
            }
            "char" => {
                let a = self.args(name, &[Type::I64], args, line)?;
                (format!("gr_char({}, {})", a[0], line), Type::Str)
            }
            "read_file" => {
                let a = self.args(name, &[Type::Str], args, line)?;
                (format!("gr_read_file({}, {})", a[0], line), Type::Str)
            }
            "write_file" => {
                let a = self.args(name, &[Type::Str, Type::Str], args, line)?;
                (format!("gr_write_file({}, {}, {})", a[0], a[1], line), Type::Void)
            }
            "append_file" => {
                let a = self.args(name, &[Type::Str, Type::Str], args, line)?;
                (format!("gr_append_file({}, {}, {})", a[0], a[1], line), Type::Void)
            }
            "file_exists" => {
                let a = self.args(name, &[Type::Str], args, line)?;
                (format!("gr_file_exists({})", a[0]), Type::Bool)
            }
            "random" => {
                let a = self.args(name, &[Type::I64, Type::I64], args, line)?;
                (format!("gr_random({}, {}, {})", a[0], a[1], line), Type::I64)
            }
            "args" => {
                self.args(name, &[], args, line)?;
                ("gr_args()".into(), Type::Vec(Box::new(Type::Str)))
            }
            "exit" => {
                let a = self.args(name, &[Type::I64], args, line)?;
                (format!("(fflush(stdout), exit((int)({})))", a[0]), Type::Void)
            }
            "panic" => {
                let a = self.args(name, &[Type::Str], args, line)?;
                (format!("gr_panic({}, {})", a[0], line), Type::Void)
            }
            _ => return Ok(None),
        }))
    }

    fn args(&mut self, name: &str, params: &[Type], args: &[Expr], line: usize) -> R<Vec<String>> {
        if params.len() != args.len() {
            return self.err(line, format!("'{}' takes {} argument(s), {} given", name, params.len(), args.len()));
        }
        let mut cs = Vec::new();
        for (i, (p, a)) in params.iter().zip(args).enumerate() {
            let (c, t) = self.typed(a, Some(p))?;
            if !compatible(p, &t) {
                return self.err(line, format!("argument {} of '{}' must be {}, found {}", i + 1, name, p.name(), t.name()));
            }
            cs.push(c);
        }
        Ok(cs)
    }

    fn fmt_value(&mut self, e: &Expr, fmt: &mut String, cargs: &mut Vec<String>, line: usize) -> R<()> {
        let (c, t) = self.expr(e)?;
        match t {
            Type::I64 | Type::I32 => {
                fmt.push_str("%lld");
                cargs.push(format!("(long long)({})", c));
            }
            Type::F64 => {
                fmt.push_str("%g");
                cargs.push(c);
            }
            Type::Bool => {
                fmt.push_str("%s");
                cargs.push(format!("(({}) ? \"true\" : \"false\")", c));
            }
            Type::Str => {
                fmt.push_str("%s");
                cargs.push(c);
            }
            Type::Named(n) if self.enums.contains_key(&n) => {
                fmt.push_str("%s");
                cargs.push(format!("gr_{}__names[{}]", n, c));
            }
            other => return self.err(line, format!("cannot print a {} directly; print its parts", other.name())),
        }
        Ok(())
    }

    // "text {expr} text" -> printf format + C arguments
    fn interp(&mut self, s: &str, line: usize) -> R<(String, Vec<String>)> {
        let mut fmt = String::new();
        let mut cargs = Vec::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '{' && i + 1 < chars.len() && chars[i + 1] == '{' {
                fmt.push('{');
                i += 2;
            } else if c == '}' && i + 1 < chars.len() && chars[i + 1] == '}' {
                fmt.push('}');
                i += 2;
            } else if c == '{' {
                let close = match chars[i..].iter().position(|x| *x == '}') {
                    Some(p) => i + p,
                    None => return self.err(line, "missing '}' in text (use '{{' for a real brace)".into()),
                };
                let src: String = chars[i + 1..close].iter().collect();
                let ex = parse_embedded(&src, line, &self.file)?;
                self.fmt_value(&ex, &mut fmt, &mut cargs, line)?;
                i = close + 1;
            } else if c == '}' {
                return self.err(line, "unmatched '}' in text (use '}}')".into());
            } else {
                if c == '%' {
                    fmt.push('%');
                }
                fmt.push(c);
                i += 1;
            }
        }
        Ok((fmt, cargs))
    }

    fn print(&mut self, args: &[Expr], line: usize) -> R<(String, Type)> {
        if args.len() != 1 {
            return self.err(line, "print takes exactly one thing to show".into());
        }
        let (mut fmt, cargs) = match &args[0] {
            Expr::Str(s, l) => self.interp(s, *l)?,
            other => {
                let mut f = String::new();
                let mut a = Vec::new();
                self.fmt_value(other, &mut f, &mut a, line)?;
                (f, a)
            }
        };
        fmt.push('\n');
        let mut call = format!("printf({}", c_str(&fmt));
        for a in cargs {
            call.push_str(", ");
            call.push_str(&a);
        }
        call.push(')');
        Ok((call, Type::Void))
    }
}

fn root_var(e: &Expr) -> Option<String> {
    match e {
        Expr::Var(n, _) => Some(n.clone()),
        Expr::Field(o, _, _) | Expr::Index(o, _, _) => root_var(o),
        _ => None,
    }
}

fn field_path(e: &Expr) -> Vec<String> {
    match e {
        Expr::Var(n, _) => vec![n.clone()],
        Expr::Field(o, f, _) => {
            let mut p = field_path(o);
            p.push(f.clone());
            p
        }
        _ => vec![],
    }
}

fn stmt_line(s: &Stmt) -> usize {
    match s {
        Stmt::Let { line, .. }
        | Stmt::Assign { line, .. }
        | Stmt::If { line, .. }
        | Stmt::While { line, .. }
        | Stmt::For { line, .. }
        | Stmt::ForEach { line, .. }
        | Stmt::Match { line, .. }
        | Stmt::On { line, .. }
        | Stmt::Unwrap { line, .. }
        | Stmt::CallBlock { line, .. } => *line,
        Stmt::Return(_, l) | Stmt::Break(l) | Stmt::Continue(l) => *l,
        Stmt::Expr(e) => e.line(),
    }
}
