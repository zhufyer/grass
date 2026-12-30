// Grass stage-0 syntax tree.

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    I64,
    I32,
    F64,
    Bool,
    Str,
    Void,
    Named(String),
    Vec(Box<Type>),
    Opt(Box<Type>),
}

impl Type {
    pub fn is_int(&self) -> bool {
        matches!(self, Type::I64 | Type::I32)
    }
    pub fn is_num(&self) -> bool {
        self.is_int() || *self == Type::F64
    }
    pub fn name(&self) -> String {
        match self {
            Type::I64 => "int".into(),
            Type::I32 => "i32".into(),
            Type::F64 => "float".into(),
            Type::Bool => "bool".into(),
            Type::Str => "str".into(),
            Type::Void => "void".into(),
            Type::Named(n) => n.clone(),
            Type::Vec(t) => format!("Vec[{}]", t.name()),
            Type::Opt(t) => format!("{}?", t.name()),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Str(String, usize),
    Bool(bool),
    Var(String, usize),
    Bin(String, Box<Expr>, Box<Expr>, usize),
    Unary(String, Box<Expr>, usize),
    Call(String, Vec<Expr>, usize),
    Method(Box<Expr>, String, Vec<Expr>, usize),
    Field(Box<Expr>, String, usize),
    StructLit(String, Vec<(String, Expr)>, usize),
    Index(Box<Expr>, Box<Expr>, usize),
    Array(Vec<Expr>, usize),
    None(usize),
}

impl Expr {
    pub fn line(&self) -> usize {
        match self {
            Expr::Var(_, l)
            | Expr::Bin(_, _, _, l)
            | Expr::Unary(_, _, l)
            | Expr::Call(_, _, l)
            | Expr::Method(_, _, _, l)
            | Expr::Field(_, _, l)
            | Expr::StructLit(_, _, l)
            | Expr::Index(_, _, l)
            | Expr::Array(_, l)
            | Expr::Str(_, l)
            | Expr::None(l) => *l,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, mutable: bool, ty: Option<Type>, init: Expr, line: usize },
    Assign { target: Expr, op: Option<String>, value: Expr, line: usize },
    Expr(Expr),
    If { cond: Expr, then: Vec<Stmt>, els: Option<Vec<Stmt>>, line: usize },
    While { cond: Expr, body: Vec<Stmt>, line: usize },
    For { var: String, start: Expr, end: Expr, body: Vec<Stmt>, line: usize },
    ForEach { var: String, iter: Expr, body: Vec<Stmt>, line: usize },
    Match { subject: Expr, arms: Vec<(Pattern, Vec<Stmt>)>, line: usize },
    On { event: Expr, body: Vec<Stmt>, line: usize },
    Unwrap { name: String, value: Expr, els: Vec<Stmt>, line: usize },
    CallBlock { call: Expr, body: Vec<Stmt>, line: usize },
    Return(Option<Expr>, usize),
    Break(usize),
    Continue(usize),
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wild,
    Int(i64),
    Str(String),
    Variant(Option<String>, String),
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<String>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub struct Func {
    pub name: String,
    pub recv: Option<(String, bool)>, // (struct name, is `mut self`)
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<Field>,
    pub line: usize,
}

#[derive(Debug, Default)]
pub struct Program {
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub funcs: Vec<Func>,
    pub script: Vec<Stmt>, // top-level statements (script mode)
}
