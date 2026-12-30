// Grass stage-0 lexer: source text -> tokens.

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    Kw(&'static str),
    Sym(&'static str),
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

const KEYWORDS: &[&str] = &[
    "fn", "let", "var", "if", "else", "while", "for", "in", "return", "struct", "impl", "true",
    "false", "mut", "break", "continue", "match", "enum", "fix", "on", "none",
];

const SYMBOLS: &[&str] = &[
    "<<=", ">>=", "??", "..", "->", "++", "--", "%=", "&=", "|=", "^=", "<<", ">>", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "&&", "||", "=>", "(", ")", "{", "}",
    "[", "]", ",", ":", ";", ".", "=", "<", ">", "+", "-", "*", "/", "%", "!", "?", "&", "|", "^", "~",
];

pub fn lex(src: &str, start_line: usize) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let (mut i, mut line, mut col) = (0usize, start_line, 1usize);
    while i < chars.len() {
        let c = chars[i];
        let (tl, tc) = (line, col);
        if c == '\n' {
            toks.push(Token { tok: Tok::Newline, line, col });
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let s = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let w: String = chars[s..i].iter().collect();
            col += i - s;
            let tok = match KEYWORDS.iter().find(|k| **k == w) {
                Some(k) => Tok::Kw(k),
                None => Tok::Ident(w),
            };
            toks.push(Token { tok, line: tl, col: tc });
            continue;
        }
        if c.is_ascii_digit() {
            let s = i;
            let mut is_float = false;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                is_float = true;
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let w: String = chars[s..i].iter().filter(|c| **c != '_').collect();
            col += i - s;
            let tok = if is_float {
                Tok::Float(w.parse().map_err(|_| format!("{}:{}: bad number", tl, tc))?)
            } else {
                Tok::Int(w.parse().map_err(|_| format!("{}:{}: integer too large", tl, tc))?)
            };
            toks.push(Token { tok, line: tl, col: tc });
            continue;
        }
        if c == '"' || c == '\'' {
            let q = c;
            i += 1;
            col += 1;
            let mut s = String::new();
            loop {
                if i >= chars.len() || chars[i] == '\n' {
                    return Err(format!("{}:{}: unterminated string", tl, tc));
                }
                let ch = chars[i];
                i += 1;
                col += 1;
                if ch == q {
                    break;
                }
                if ch == '\\' && i < chars.len() {
                    let e = chars[i];
                    i += 1;
                    col += 1;
                    s.push(match e {
                        'n' => '\n',
                        't' => '\t',
                        '0' => '\0',
                        '\\' => '\\',
                        '"' => '"',
                        '\'' => '\'',
                        other => return Err(format!("{}:{}: unknown escape \\{}", line, col, other)),
                    });
                } else {
                    s.push(ch);
                }
            }
            toks.push(Token { tok: Tok::Str(s), line: tl, col: tc });
            continue;
        }
        let rest: String = chars[i..chars.len().min(i + 3)].iter().collect();
        match SYMBOLS.iter().find(|s| rest.starts_with(**s)) {
            Some(s) => {
                i += s.len();
                col += s.len();
                toks.push(Token { tok: Tok::Sym(s), line: tl, col: tc });
            }
            None => return Err(format!("{}:{}: unexpected character '{}'", tl, tc, c)),
        }
    }
    toks.push(Token { tok: Tok::Eof, line, col });
    Ok(toks)
}
