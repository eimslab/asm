// 词法分析：MASM/TASM 风格。
//
// - `;` 到行尾为注释
// - 标识符可含字母、数字、下划线；以 `.` 开头的伪指令（.data/.code/.model/.stack/.8086）整体作为一个 Ident
// - 数字：十进制 123 / 123d，十六进制 0FFh / 1234h（必须以数字开头），二进制 1010b
// - 字符串：'...' 或 "..."，支持同类引号双写转义（'' 或 ""）
// - 单字符标点：, : [ ] + - * / ( ) ? $
// - 行尾产生 Newline 用于语句分隔

use crate::token::{Token, TokenType};

fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\u{3000}' | '\r' | '\t' | '\u{0b}')
}

#[derive(Debug)]
pub struct LexError {
    pub msg: String,
}

fn err(row: usize, col: i64, msg: &str) -> LexError {
    LexError {
        msg: format!("  lex error at: {} row {} col. {}", row, col, msg),
    }
}

// 解析一个“以数字开头的字符 run”，返回整数值。
// run 全部为字母数字。失败返回 None。
fn parse_number_run(run: &str) -> Option<i64> {
    if run.is_empty() {
        return None;
    }
    let lower = run.to_ascii_lowercase();
    let bytes = lower.as_bytes();

    // 十六进制：以 h 结尾
    if let Some(prefix) = lower.strip_suffix('h') {
        if !prefix.is_empty() && prefix.bytes().all(|c| c.is_ascii_hexdigit()) {
            return i64::from_str_radix(prefix, 16).ok();
        }
        return None;
    }
    // 二进制：以 b 结尾且前缀全为 0/1
    if let Some(prefix) = lower.strip_suffix('b') {
        if !prefix.is_empty() && prefix.bytes().all(|c| c == b'0' || c == b'1') {
            return i64::from_str_radix(prefix, 2).ok();
        }
        // 形如 1234b 不是合法二进制，回退：若整体是十进制（含末尾 b 无效）则不当作数字
        return None;
    }
    // 显式十进制：以 d 结尾
    if let Some(prefix) = lower.strip_suffix('d') {
        if !prefix.is_empty() && prefix.bytes().all(|c| c.is_ascii_digit()) {
            return prefix.parse::<i64>().ok();
        }
        return None;
    }
    // 普通十进制
    if bytes.iter().all(|c| c.is_ascii_digit()) {
        return run.parse::<i64>().ok();
    }
    let _ = bytes;
    None
}

pub fn lexical_analysis(source: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens: Vec<Token> = Vec::new();

    let mut src = String::from(source);
    if src.starts_with('\u{feff}') {
        src.drain(..3);
    }
    // 确保末尾有换行，终结最后一个 token
    if !src.ends_with('\n') {
        src.push('\n');
    }
    let chars: Vec<char> = src.chars().collect();

    let mut row: usize = 1;
    let mut col: i64 = 0;
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];

        // 换行
        if c == '\n' {
            // 折叠连续空行：仅在上一 token 不是 Newline 时压入
            if tokens.last().map_or(true, |t| t.type_ != TokenType::Newline) {
                tokens.push(Token::new(row, TokenType::Newline, "\n".to_string()));
            }
            row += 1;
            col = 0;
            i += 1;
            continue;
        }
        // 制表/空格
        if is_ws(c) {
            col += 1;
            i += 1;
            continue;
        }
        // 注释
        if c == ';' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        // 字符串 '...' 或 "..."
        if c == '\'' || c == '"' {
            let quote = c;
            let start_col = col;
            i += 1;
            col += 1;
            let mut content = String::new();
            loop {
                if i >= chars.len() {
                    return Err(err(row, start_col, "string not closed."));
                }
                let ch = chars[i];
                if ch == quote {
                    // 双写转义
                    if i + 1 < chars.len() && chars[i + 1] == quote {
                        content.push(ch);
                        i += 2;
                        col += 2;
                        continue;
                    }
                    i += 1;
                    col += 1;
                    break;
                }
                if ch == '\n' {
                    return Err(err(row, start_col, "string not closed before newline."));
                }
                content.push(ch);
                i += 1;
                col += 1;
            }
            tokens.push(Token::new(row, TokenType::String, content));
            continue;
        }

        // 单字符标点
        macro_rules! punct {
            ($ty:expr, $name:expr) => {{
                tokens.push(Token::new(row, $ty, $name.to_string()));
                col += 1;
                i += 1;
            }};
        }
        match c {
            ',' => {
                punct!(TokenType::Comma, ",");
                continue;
            }
            ':' => {
                punct!(TokenType::Colon, ":");
                continue;
            }
            '[' => {
                punct!(TokenType::LBracket, "[");
                continue;
            }
            ']' => {
                punct!(TokenType::RBracket, "]");
                continue;
            }
            '+' => {
                punct!(TokenType::Plus, "+");
                continue;
            }
            '-' => {
                punct!(TokenType::Minus, "-");
                continue;
            }
            '*' => {
                punct!(TokenType::Star, "*");
                continue;
            }
            '/' => {
                punct!(TokenType::Slash, "/");
                continue;
            }
            '(' => {
                punct!(TokenType::LParen, "(");
                continue;
            }
            ')' => {
                punct!(TokenType::RParen, ")");
                continue;
            }
            '?' => {
                punct!(TokenType::Question, "?");
                continue;
            }
            '$' => {
                punct!(TokenType::Dollar, "$");
                continue;
            }
            _ => {}
        }

        // 以 . 开头的伪指令：. 后跟字母/数字，整体作 Ident
        if c == '.' && i + 1 < chars.len() && (chars[i + 1].is_ascii_alphanumeric()) {
            let mut buf = String::new();
            buf.push(c);
            i += 1;
            col += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.') {
                buf.push(chars[i]);
                i += 1;
                col += 1;
            }
            tokens.push(Token::new(row, TokenType::Ident, buf.to_ascii_lowercase()));
            continue;
        }

        // 标识符（字母/_/. 开头）或数字（数字开头）。@ 开头为 @data 等预定义符号。
        if c.is_ascii_alphabetic() || c == '_' || c == '.' || c.is_ascii_digit() || c == '@' {
            let start_col = col;
            let mut buf = String::new();
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.' || chars[i] == '@')
            {
                buf.push(chars[i]);
                i += 1;
                col += 1;
            }
            // 以数字开头 → 尝试解析为数字
            if buf.chars().next().map_or(false, |c| c.is_ascii_digit()) {
                match parse_number_run(&buf) {
                    Some(v) => tokens.push(Token::new(row, TokenType::Number, v.to_string())),
                    None => return Err(err(row, start_col, &format!("invalid number: \"{}\".", buf))),
                }
            } else {
                tokens.push(Token::new(row, TokenType::Ident, buf.to_ascii_lowercase()));
            }
            continue;
        }

        return Err(err(row, col, &format!("unexpected char: '{}'.", c)));
    }

    // 末尾保留一个换行即可
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_nl(t: Vec<Token>) -> Vec<Token> {
        t.into_iter().filter(|x| x.type_ != TokenType::Newline).collect()
    }

    #[test]
    fn lex_basic() {
        let src = "mov ax, 0FFh ; comment\nadd ax, bx\n";
        let t = no_nl(lexical_analysis(src).unwrap());
        assert_eq!(t[0].name, "mov");
        assert_eq!(t[1].name, "ax");
        assert_eq!(t[2].type_, TokenType::Comma);
        assert_eq!(t[3].name, "255");
        assert_eq!(t[3].type_, TokenType::Number);
    }

    #[test]
    fn lex_string_and_dot() {
        let src = ".data\nmsg db \"Hi$\", 0\n";
        let t = no_nl(lexical_analysis(src).unwrap());
        assert_eq!(t[0].name, ".data");
        assert_eq!(t[0].type_, TokenType::Ident);
        assert_eq!(t[1].name, "msg");
        assert_eq!(t[2].name, "db");
        assert_eq!(t[3].type_, TokenType::String);
        assert_eq!(t[3].name, "Hi$");
    }

    #[test]
    fn lex_brackets() {
        let src = "mov al, [bx+si+1]\n";
        let t = no_nl(lexical_analysis(src).unwrap());
        assert_eq!(t[3].type_, TokenType::LBracket);
        assert_eq!(t[4].name, "bx");
        assert_eq!(t[5].type_, TokenType::Plus);
    }
}
