// Grass stage-0 parser: tokens -> AST (recursive descent).
use crate::ast::*;
use crate::lexer::{lex, Tok, Token};

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
    file: String,
}

type R<T> = Result<T, String>;

impl Parser {
    pub fn new(toks: Vec<Token>, file: &str) -> Self {
        Parser { toks, pos: 0, file: file.to_string() }
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }
    fn line(&self) -> usize {
        self.toks[self.pos].line
    }
    fn next(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    fn err<T>(&self, msg: &str) -> R<T> {
        let t = &self.toks[self.pos];
        Err(format!("{}:{}:{}: {} (found {})", self.file, t.line, t.col, msg, show(&t.tok)))
    }
    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Sym(x) if *x == s)
    }
    fn is_kw(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Kw(x) if *x == s)
    }
    fn expect_sym(&mut self, s: &str) -> R<()> {
        if self.is_sym(s) {
            self.next();
            Ok(())
        } else {
            self.err(&format!("expected '{}'", s))
        }
    }
    fn ident(&mut self) -> R<String> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.next();
                Ok(s)
            }
            _ => self.err("expected a name"),
        }
    }
    fn skip_nl(&mut self) {
        while matches!(self.peek(), Tok::Newline | Tok::Sym(";")) {
            self.next();
        }
    }

    pub fn program(&mut self) -> R<Program> {
        let mut p = Program::default();
        loop {
            self.skip_nl();
            match self.peek().clone() {
                Tok::Eof => break,
                Tok::Kw("fn") => p.funcs.push(self.func(None)?),
                Tok::Kw("struct") => p.structs.push(self.struct_def()?),
                Tok::Kw("enum") => p.enums.push(self.enum_def()?),
                Tok::Kw("impl") => {
                    self.next();
                    let name = self.ident()?;
                    self.expect_sym("{")?;
                    loop {
                        self.skip_nl();
                        if self.is_sym("}") {
                            self.next();
                            break;
                        }
                        if !self.is_kw("fn") {
                            return self.err("expected 'fn' inside impl");
                        }
                        p.funcs.push(self.func(Some(name.clone()))?);
                    }
                }
                _ => {
                    // script mode: code outside functions runs from top to bottom
                    p.script.push(self.stmt()?);
                    if !matches!(self.peek(), Tok::Newline | Tok::Sym(";") | Tok::Eof) {
                        return self.err("expected end of statement");
                    }
                }
            }
        }
        Ok(p)
    }

    fn ty(&mut self) -> R<Type> {
        let n = self.ident()?;
        if n == "Vec" {
            self.expect_sym("[")?;
            let inner = self.ty()?;
            self.expect_sym("]")?;
            return Ok(self.opt_suffix(Type::Vec(Box::new(inner))));
        }
        let t = match n.as_str() {
            "i64" | "int" => Type::I64,
            "i32" => Type::I32,
            "f64" | "float" => Type::F64,
            "bool" => Type::Bool,
            "str" => Type::Str,
            _ => Type::Named(n),
        };
        Ok(self.opt_suffix(t))
    }

    // `T?` = maybe a T, maybe nothing
    fn opt_suffix(&mut self, t: Type) -> Type {
        if matches!(self.peek(), Tok::Sym("?")) {
            self.next();
            Type::Opt(Box::new(t))
        } else {
            t
        }
    }

    fn enum_def(&mut self) -> R<EnumDef> {
        let line = self.line();
        self.next();
        let name = self.ident()?;
        self.expect_sym("{")?;
        let mut variants = Vec::new();
        loop {
            self.skip_nl();
            if self.is_sym(",") {
                self.next();
                continue;
            }
            if self.is_sym("}") {
                self.next();
                break;
            }
            variants.push(self.ident()?);
        }
        Ok(EnumDef { name, variants, line })
    }

    fn match_stmt(&mut self) -> R<Stmt> {
        let line = self.line();
        self.next(); // match
        let subject = self.expr()?;
        self.expect_sym("{")?;
        let mut arms = Vec::new();
        loop {
            self.skip_nl();
            if self.is_sym(",") {
                self.next();
                continue;
            }
            if self.is_sym("}") {
                self.next();
                break;
            }
            let pat = self.pattern()?;
            self.expect_sym("=>")?;
            let body = if self.is_sym("{") { self.block()? } else { vec![self.stmt()?] };
            arms.push((pat, body));
        }
        Ok(Stmt::Match { subject, arms, line })
    }

    fn pattern(&mut self) -> R<Pattern> {
        match self.peek().clone() {
            Tok::Int(n) => {
                self.next();
                Ok(Pattern::Int(n))
            }
            Tok::Sym("-") => {
                self.next();
                match self.peek().clone() {
                    Tok::Int(n) => {
                        self.next();
                        Ok(Pattern::Int(-n))
                    }
                    _ => self.err("expected a number"),
                }
            }
            Tok::Str(s) => {
                self.next();
                Ok(Pattern::Str(s))
            }
            Tok::Ident(n) => {
                self.next();
                if n == "_" {
                    return Ok(Pattern::Wild);
                }
                if self.is_sym(".") {
                    self.next();
                    let v = self.ident()?;
                    Ok(Pattern::Variant(Some(n), v))
                } else {
                    Ok(Pattern::Variant(None, n))
                }
            }
            _ => self.err("expected a pattern (a value, an enum case, or _)"),
        }
    }

    fn struct_def(&mut self) -> R<StructDef> {
        let line = self.line();
        self.next();
        let name = self.ident()?;
        self.expect_sym("{")?;
        let mut fields = Vec::new();
        loop {
            self.skip_nl();
            if self.is_sym(",") {
                self.next();
                continue;
            }
            if self.is_sym("}") {
                self.next();
                break;
            }
            let fname = self.ident()?;
            self.expect_sym(":")?;
            let ty = self.ty()?;
            let default = if self.is_sym("=") {
                self.next();
                Some(self.expr()?)
            } else {
                None
            };
            fields.push(Field { name: fname, ty, default });
        }
        Ok(StructDef { name, fields, line })
    }

    fn func(&mut self, owner: Option<String>) -> R<Func> {
        let line = self.line();
        self.next(); // fn
        let name = self.ident()?;
        self.expect_sym("(")?;
        let mut params = Vec::new();
        let mut recv = None;
        loop {
            self.skip_nl();
            if self.is_sym(")") {
                self.next();
                break;
            }
            let is_mut = if self.is_kw("mut") {
                self.next();
                true
            } else {
                false
            };
            let pname = self.ident()?;
            if pname == "self" {
                match &owner {
                    Some(o) if params.is_empty() && recv.is_none() => recv = Some((o.clone(), is_mut)),
                    _ => return self.err("'self' is only allowed as the first parameter of a method"),
                }
            } else {
                if is_mut {
                    return self.err("'mut' is only allowed on 'self' in Grass-0");
                }
                self.expect_sym(":")?;
                let ty = self.ty()?;
                params.push(Param { name: pname, ty });
            }
            if self.is_sym(",") {
                self.next();
            }
        }
        let ret = if self.is_sym("->") {
            self.next();
            self.ty()?
        } else {
            Type::Void
        };
        let body = self.block()?;
        Ok(Func { name, recv, params, ret, body, line })
    }

    fn block(&mut self) -> R<Vec<Stmt>> {
        self.expect_sym("{")?;
        let mut stmts = Vec::new();
        loop {
            self.skip_nl();
            if self.is_sym("}") {
                self.next();
                return Ok(stmts);
            }
            if matches!(self.peek(), Tok::Eof) {
                return self.err("missing '}'");
            }
            stmts.push(self.stmt()?);
            if !matches!(self.peek(), Tok::Newline | Tok::Sym(";") | Tok::Sym("}")) {
                return self.err("expected end of statement");
            }
        }
    }

    fn stmt(&mut self) -> R<Stmt> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Kw(k @ ("let" | "var")) => {
                self.err(&format!("'{}' is not needed in Grass: write 'x = 1' to make a variable, or 'fix x = 1' for a value that never changes", k))
            }
            Tok::Kw("fix") => {
                self.next();
                let name = self.ident()?;
                let ty = if self.is_sym(":") {
                    self.next();
                    Some(self.ty()?)
                } else {
                    None
                };
                self.expect_sym("=")?;
                let init = self.expr()?;
                Ok(Stmt::Let { name, mutable: false, ty, init, line })
            }
            Tok::Ident(name) if matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Sym(":"))) => {
                // typed variable: `nums: Vec[int] = []`
                self.next();
                self.next();
                let ty = Some(self.ty()?);
                self.expect_sym("=")?;
                let init = self.expr()?;
                Ok(Stmt::Let { name, mutable: true, ty, init, line })
            }
            Tok::Kw("on") => {
                self.next();
                let event = self.postfix()?;
                let body = self.block()?;
                Ok(Stmt::On { event, body, line })
            }
            Tok::Kw("if") => self.if_stmt(),
            Tok::Kw("match") => self.match_stmt(),
            Tok::Kw("while") => {
                self.next();
                let cond = self.expr()?;
                let body = self.block()?;
                Ok(Stmt::While { cond, body, line })
            }
            Tok::Kw("for") => {
                self.next();
                // `for (i in 1..4) {` (Java style) or `for i in 1..4 {`
                let paren = if self.is_sym("(") { self.next(); true } else { false };
                let var = self.ident()?;
                if !self.is_kw("in") {
                    return self.err("expected 'in'");
                }
                self.next();
                let start = self.expr()?;
                if !self.is_sym("..") {
                    if paren { self.expect_sym(")")?; }
                    let body = self.block()?;
                    return Ok(Stmt::ForEach { var, iter: start, body, line });
                }
                self.next();
                let end = self.expr()?;
                if paren { self.expect_sym(")")?; }
                let body = self.block()?;
                Ok(Stmt::For { var, start, end, body, line })
            }
            Tok::Kw("return") => {
                self.next();
                if matches!(self.peek(), Tok::Newline | Tok::Sym("}") | Tok::Sym(";")) {
                    Ok(Stmt::Return(None, line))
                } else {
                    Ok(Stmt::Return(Some(self.expr()?), line))
                }
            }
            Tok::Kw("break") => {
                self.next();
                Ok(Stmt::Break(line))
            }
            Tok::Kw("continue") => {
                self.next();
                Ok(Stmt::Continue(line))
            }
            _ => {
                let e = self.expr()?;
                let op = match self.peek() {
                    Tok::Sym("=") => Some(None),
                    Tok::Sym("+=") => Some(Some("+")),
                    Tok::Sym("-=") => Some(Some("-")),
                    Tok::Sym("*=") => Some(Some("*")),
                    Tok::Sym("/=") => Some(Some("/")),
                    Tok::Sym("%=") => Some(Some("%")),
                    Tok::Sym("&=") => Some(Some("&")),
                    Tok::Sym("|=") => Some(Some("|")),
                    Tok::Sym("^=") => Some(Some("^")),
                    Tok::Sym("<<=") => Some(Some("<<")),
                    Tok::Sym(">>=") => Some(Some(">>")),
                    Tok::Sym("++") | Tok::Sym("--") => {
                        // `x++` / `x--` (statements only, like Go)
                        let o = if self.is_sym("++") { "+" } else { "-" };
                        self.next();
                        return Ok(Stmt::Assign { target: e, op: Some(o.to_string()), value: Expr::Int(1), line });
                    }
                    _ => None,
                };
                match op {
                    Some(op) => {
                        self.next();
                        let value = self.expr()?;
                        if op.is_none() && self.is_kw("else") {
                            // `user = find(name) else { ... }`
                            let name = match &e {
                                Expr::Var(n, _) => n.clone(),
                                _ => return self.err("'... else { }' needs a plain variable name on the left"),
                            };
                            self.next();
                            let els = self.block()?;
                            return Ok(Stmt::Unwrap { name, value, els, line });
                        }
                        Ok(Stmt::Assign { target: e, op: op.map(|s| s.to_string()), value, line })
                    }
                    None => {
                        if self.is_sym("{") {
                            // `console.enter { ... }`  or  `uuid(username) { ... }`
                            let body = self.block()?;
                            return Ok(match &e {
                                Expr::Call(..) => Stmt::CallBlock { call: e, body, line },
                                _ => Stmt::On { event: e, body, line },
                            });
                        }
                        Ok(Stmt::Expr(e))
                    }
                }
            }
        }
    }

    fn if_stmt(&mut self) -> R<Stmt> {
        let line = self.line();
        self.next(); // if
        let cond = self.expr()?;
        let then = self.block()?;
        // allow `}\n else {`
        let save = self.pos;
        self.skip_nl();
        let els = if self.is_kw("else") {
            self.next();
            if self.is_kw("if") {
                Some(vec![self.if_stmt()?])
            } else {
                Some(self.block()?)
            }
        } else {
            self.pos = save;
            None
        };
        Ok(Stmt::If { cond, then, els, line })
    }

    pub fn expr(&mut self) -> R<Expr> {
        self.binary(0)
    }

    fn binary(&mut self, level: usize) -> R<Expr> {
        const LEVELS: &[&[&str]] = &[
            &["??"],
            &["||"],
            &["&&"],
            &["==", "!=", "<", "<=", ">", ">="],
            &["|"],
            &["^"],
            &["&"],
            &["<<", ">>"],
            &["+", "-"],
            &["*", "/", "%"],
        ];
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        loop {
            let op = match self.peek() {
                Tok::Sym(s) if LEVELS[level].contains(s) => s.to_string(),
                _ => break,
            };
            let line = self.line();
            self.next();
            self.skip_nl();
            let right = self.binary(level + 1)?;
            if level == 3 {
                if let Expr::Bin(o, ..) = &left {
                    if ["==", "!=", "<", "<=", ">", ">="].contains(&o.as_str()) {
                        return self.err("chained comparison is not allowed; use &&");
                    }
                }
            }
            left = Expr::Bin(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn unary(&mut self) -> R<Expr> {
        let line = self.line();
        if self.is_sym("-") || self.is_sym("!") || self.is_sym("~") {
            let op = if self.is_sym("-") { "-" } else if self.is_sym("!") { "!" } else { "~" };
            self.next();
            let e = self.unary()?;
            return Ok(Expr::Unary(op.to_string(), Box::new(e), line));
        }
        self.postfix()
    }

    fn args(&mut self) -> R<Vec<Expr>> {
        self.expect_sym("(")?;
        let mut args = Vec::new();
        loop {
            self.skip_nl();
            if self.is_sym(")") {
                self.next();
                return Ok(args);
            }
            args.push(self.expr()?);
            self.skip_nl();
            if self.is_sym(",") {
                self.next();
            } else if !self.is_sym(")") {
                return self.err("expected ',' or ')'");
            }
        }
    }

    fn postfix(&mut self) -> R<Expr> {
        let mut e = self.primary()?;
        loop {
            if self.is_sym(".") {
                let line = self.line();
                self.next();
                let name = self.ident()?;
                if self.is_sym("(") {
                    let a = self.args()?;
                    e = Expr::Method(Box::new(e), name, a, line);
                } else {
                    e = Expr::Field(Box::new(e), name, line);
                }
            } else if self.is_sym("[") {
                let line = self.line();
                self.next();
                let i = self.expr()?;
                self.expect_sym("]")?;
                e = Expr::Index(Box::new(e), Box::new(i), line);
            } else {
                return Ok(e);
            }
        }
    }

    fn primary(&mut self) -> R<Expr> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Int(n) => {
                self.next();
                Ok(Expr::Int(n))
            }
            Tok::Float(f) => {
                self.next();
                Ok(Expr::Float(f))
            }
            Tok::Str(s) => {
                self.next();
                Ok(Expr::Str(s, line))
            }
            Tok::Kw("true") => {
                self.next();
                Ok(Expr::Bool(true))
            }
            Tok::Kw("false") => {
                self.next();
                Ok(Expr::Bool(false))
            }
            Tok::Kw("none") => {
                self.next();
                Ok(Expr::None(line))
            }
            Tok::Sym("[") => {
                self.next();
                let mut items = Vec::new();
                loop {
                    self.skip_nl();
                    if self.is_sym("]") {
                        self.next();
                        break;
                    }
                    items.push(self.expr()?);
                    self.skip_nl();
                    if self.is_sym(",") {
                        self.next();
                    }
                }
                Ok(Expr::Array(items, line))
            }
            Tok::Sym("(") => {
                self.next();
                self.skip_nl();
                let e = self.expr()?;
                self.skip_nl();
                self.expect_sym(")")?;
                Ok(e)
            }
            Tok::Ident(name) => {
                self.next();
                if self.is_sym("(") {
                    let a = self.args()?;
                    Ok(Expr::Call(name, a, line))
                } else if self.is_sym("{") && name.chars().next().map_or(false, |c| c.is_uppercase()) {
                    self.next();
                    let mut fields = Vec::new();
                    loop {
                        self.skip_nl();
                        if self.is_sym("}") {
                            self.next();
                            break;
                        }
                        let f = self.ident()?;
                        self.expect_sym(":")?;
                        self.skip_nl();
                        fields.push((f, self.expr()?));
                        self.skip_nl();
                        if self.is_sym(",") {
                            self.next();
                        }
                    }
                    Ok(Expr::StructLit(name, fields, line))
                } else {
                    Ok(Expr::Var(name, line))
                }
            }
            _ => self.err("expected an expression"),
        }
    }
}

fn show(t: &Tok) -> String {
    match t {
        Tok::Ident(s) => format!("'{}'", s),
        Tok::Int(n) => n.to_string(),
        Tok::Float(f) => f.to_string(),
        Tok::Str(_) => "string".into(),
        Tok::Kw(k) | Tok::Sym(k) => format!("'{}'", k),
        Tok::Newline => "end of line".into(),
        Tok::Eof => "end of file".into(),
    }
}

/// Parse an expression embedded in a string interpolation like "{p.hp}".
pub fn parse_embedded(src: &str, line: usize, file: &str) -> R<Expr> {
    let toks = lex(src, line).map_err(|e| format!("{}:{}", file, e))?;
    let mut p = Parser::new(toks, file);
    let e = p.expr()?;
    if !matches!(p.peek(), Tok::Eof) {
        return p.err("unexpected text inside {...}");
    }
    Ok(e)
}
