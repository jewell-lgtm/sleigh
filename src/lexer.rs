use num_bigint::BigInt;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(BigInt),
    Str(String),
    Char(char),
    Ident(String),
    Op(String),   // symbolic operators: + - * >> |> == etc.
    LParen,
    RParen,
    LBracket,
    RBracket,
    HashBracket, // #[
    LBrace,
    RBrace,
    Comma,
    Colon,
    Arrow, // =>
    Eq,    // =
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
    /// true if whitespace (not newline) or line start precedes this token
    pub space_before: bool,
}

const OP_CHARS: &str = "+-*/%<>=!&|^~?@$.";

pub fn lex(src: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    let mut space = true;
    macro_rules! push {
        ($t:expr, $l:expr, $c:expr) => {{
            toks.push(Token { tok: $t, line: $l, col: $c, space_before: space });
            space = false;
        }};
    }
    while i < chars.len() {
        let c = chars[i];
        let (l0, c0) = (line, col);
        // comments: '#' not followed by '['
        if c == '#' && chars.get(i + 1) != Some(&'[') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '\n' {
            push!(Tok::Newline, l0, c0);
            i += 1;
            line += 1;
            col = 1;
            space = true;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            col += 1;
            space = true;
            continue;
        }
        let start = i;
        // 0x1f, 0b1011
        if c == '0' && matches!(chars.get(i + 1), Some('x' | 'b')) && chars.get(i + 2).is_some_and(|d| d.is_ascii_hexdigit()) {
            let radix = if chars[i + 1] == 'x' { 16 } else { 2 };
            i += 2;
            let ds = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let s: String = chars[ds..i].iter().filter(|c| **c != '_').collect();
            let n = BigInt::parse_bytes(s.as_bytes(), radix).ok_or_else(|| format!("{}:{}: bad number literal", l0, c0))?;
            col += i - start;
            push!(Tok::Int(n), l0, c0);
            continue;
        }
        if c.is_ascii_digit() {
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            let mut s: String = chars[start..i].iter().filter(|c| **c != '_').collect();
            // 1e9 style
            if i < chars.len() && chars[i] == 'e' && chars.get(i + 1).map_or(false, |c| c.is_ascii_digit()) {
                i += 1;
                let es = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let e: usize = chars[es..i].iter().collect::<String>().parse().unwrap();
                s.push_str(&"0".repeat(e));
            }
            col += i - start;
            push!(Tok::Int(s.parse().unwrap()), l0, c0);
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            col += i - start;
            let s: String = chars[start..i].iter().collect();
            push!(Tok::Ident(s), l0, c0);
            continue;
        }
        if c == '"' {
            i += 1;
            let mut s = String::new();
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    // keep escapes raw except \" \n \\ — patterns need \d etc.
                    match chars[i + 1] {
                        '"' => s.push('"'),
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        other => {
                            s.push('\\');
                            s.push(other);
                        }
                    }
                    i += 2;
                    continue;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                s.push(chars[i]);
                i += 1;
            }
            if i >= chars.len() {
                return Err(format!("{}:{}: unterminated string", l0, c0));
            }
            i += 1;
            col += i - start;
            push!(Tok::Str(s), l0, c0);
            continue;
        }
        if c == '\'' {
            let ch = match (chars.get(i + 1), chars.get(i + 2)) {
                (Some('\\'), Some(e)) => {
                    i += 1;
                    match e {
                        'n' => '\n',
                        't' => '\t',
                        o => *o,
                    }
                }
                (Some(ch), _) => *ch,
                _ => return Err(format!("{}:{}: bad char literal", l0, c0)),
            };
            if chars.get(i + 2) != Some(&'\'') {
                return Err(format!("{}:{}: bad char literal", l0, c0));
            }
            i += 3;
            col += i - start;
            push!(Tok::Char(ch), l0, c0);
            continue;
        }
        let simple = match c {
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            '[' => Some(Tok::LBracket),
            ']' => Some(Tok::RBracket),
            '{' => Some(Tok::LBrace),
            '}' => Some(Tok::RBrace),
            ',' => Some(Tok::Comma),
            ':' => Some(Tok::Colon),
            _ => None,
        };
        if let Some(t) = simple {
            i += 1;
            col += 1;
            push!(t, l0, c0);
            continue;
        }
        if c == '#' {
            i += 2;
            col += 2;
            push!(Tok::HashBracket, l0, c0);
            continue;
        }
        if OP_CHARS.contains(c) {
            while i < chars.len() && OP_CHARS.contains(chars[i]) {
                i += 1;
            }
            col += i - start;
            let s: String = chars[start..i].iter().collect();
            let t = match s.as_str() {
                "=" => Tok::Eq,
                "=>" => Tok::Arrow,
                _ => Tok::Op(s),
            };
            push!(t, l0, c0);
            continue;
        }
        return Err(format!("{}:{}: unexpected character {:?}", l0, c0, c));
    }
    toks.push(Token { tok: Tok::Eof, line, col, space_before: true });
    Ok(toks)
}
