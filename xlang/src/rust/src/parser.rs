// 词法分析 + 语法分析。

use crate::sentence::{Sentence, SentenceType};
use crate::token::{Token, TokenType};

const KEYWORDS: &[&str] = &[
    "mov", "add", "sub", "mul", "div", "idv", "mod", "inc", "dec", "push", "pop", "jmp", "jnc",
    "cmp", "int",
];

const REGISTERS: &[&str] = &["ax", "bx", "cx", "dx", "sp", "ds", "flag"];

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\u{3000}' | '\r' | '\n' | '\t' | '\u{0b}')
}

fn eq_ic(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn contains_ic(list: &[&str], s: &str) -> bool {
    list.iter().any(|x| eq_ic(x, s))
}

// 词法错误
#[derive(Debug)]
pub struct LexError {
    pub msg: String,
}

// 语法错误
#[derive(Debug)]
pub struct ParseError {
    pub msg: String,
}

// 词法分析。
//
// - `#` 前导单行注释：`#` 到行尾全部忽略
// - 标识符（标签、寄存器、指令）可包含 `_`，`_` 可以出现在开头/结尾/中间任意位置、个数不限
pub fn lexical_analysis(source: &str) -> Result<Vec<Token>, LexError> {
    // 状态转换图（与 C# 原版一致）：
    //
    // 0       -> 空格回车 0
    //         -> 结束 -> end
    //         -> 字母 1
    //         -> +,-,数字 2
    //         -> .    3
    //         -> "    4
    //         -> [    5
    //         -> ,    8 -> 增加 token -> 0
    //
    // 1       -> 字母、数字 1
    //         -> 空格回车、逗号、结束 -> 1 完成 -> 判断是否 keyword、register -> 11，12 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
    //         -> :    13 标签申明完成 -> 增加 token -> 0
    //
    // 2       -> 数字 2
    //         -> .    3
    //         -> 空格回车、逗号、结束 -> 2 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
    //
    // 3       -> 数字 3
    //         -> 空格回车、逗号、结束 -> 3 完成 -> 增加 token -> 如果是逗号 -> 增加 token -> 0
    //
    // 4       -> 非"  未结束 -> 4(如果结束 -> 异常)
    //         -> "    4 完成 -> 增加 token -> 0
    //
    // 5       -> 字母 51
    //         -> 数字 52
    //
    // 51      -> 字母 51
    //         -> ]    51 完成 -> 判断里面是否 register -> 增加 token -> 0
    //
    // 52      -> 数字 52
    //         -> ]    52 完成 -> 增加 token -> 0
    let mut tokens: Vec<Token> = Vec::new();

    // 末尾追加换行，保证最后一个 token 能正确终结
    let mut src_owned = String::from(source);
    if src_owned.starts_with('\u{feff}') {
        src_owned.drain(..3);
    }
    src_owned.push_str("\r\n");
    let chars: Vec<char> = src_owned.chars().collect();

    // 状态机状态：
    // 0 空, 1 标识符, 2 整数, 3 浮点, 4 字符串, 5 '[' 地址起始,
    // 51 寄存器地址, 52 数值地址
    let mut state: u8 = 0;
    let mut current_token = String::new();
    let mut row: usize = 0;
    let mut col: i64 = -1;

    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];

        // 记录行/列
        if c == '\n' {
            row += 1;
            col = -1;
        } else {
            col += 1;
        }

        // `#` 单行注释：跳过到行尾
        if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        match state {
            0 => {
                if is_whitespace(c) {
                    i += 1;
                    continue;
                } else if i == chars.len() - 1 {
                    break;
                } else if c.is_alphabetic() || c == '_' {
                    current_token.push(c);
                    state = 1;
                } else if c.is_ascii_digit() || c == '+' || c == '-' {
                    current_token.push(c);
                    state = 2;
                } else if c == '.' {
                    current_token.push(c);
                    state = 3;
                } else if c == '"' {
                    state = 4;
                } else if c == '[' {
                    state = 5;
                } else if c == ',' {
                    tokens.push(Token::new(row, col, TokenType::Delimiter, ",".to_string()));
                    current_token.clear();
                    state = 0;
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col.",
                            row, col
                        ),
                    });
                }
            }
            1 => {
                if c.is_alphabetic() || c.is_ascii_digit() || c == '_' {
                    current_token.push(c);
                } else if is_whitespace(c) || c == ',' || i == chars.len() - 1 {
                    if contains_ic(KEYWORDS, &current_token) {
                        tokens.push(Token::new(
                            row,
                            col,
                            TokenType::Instruct,
                            current_token.to_lowercase(),
                        ));
                        current_token.clear();
                        state = 0;
                    } else if contains_ic(REGISTERS, &current_token) {
                        tokens.push(Token::new(
                            row,
                            col,
                            TokenType::Register,
                            current_token.to_lowercase(),
                        ));
                        current_token.clear();
                        state = 0;
                    } else {
                        // 标签跳转目标（也可能是标签声明，由 ':' 处理）
                        tokens.push(Token::new(
                            row,
                            col,
                            TokenType::LabelJump,
                            current_token.to_lowercase(),
                        ));
                        current_token.clear();
                        state = 0;
                    }

                    if c == ',' {
                        tokens.push(Token::new(row, col, TokenType::Delimiter, ",".to_string()));
                    }
                } else if c == ':' {
                    if tokens.iter().any(|t| {
                        t.type_ == TokenType::Label && eq_ic(&t.name, &current_token)
                    }) {
                        return Err(LexError {
                            msg: format!(
                                "  token error at: {} row {} col. label \"{}\" repeat.",
                                row, col, current_token
                            ),
                        });
                    } else {
                        tokens.push(Token::new(
                            row,
                            col,
                            TokenType::Label,
                            current_token.to_lowercase(),
                        ));
                        current_token.clear();
                        state = 0;
                    }
                } else {
                    return Err(LexError {
                        msg: format!("  token error at: {} row {} col.", row, col),
                    });
                }
            }
            2 => {
                if c.is_ascii_digit() {
                    current_token.push(c);
                } else if c == '.' {
                    current_token.push(c);
                    state = 3;
                } else if is_whitespace(c) || c == ',' || i == chars.len() - 1 {
                    tokens.push(Token::new(row, col, TokenType::Long, current_token.clone()));
                    current_token.clear();
                    state = 0;
                    if c == ',' {
                        tokens.push(Token::new(row, col, TokenType::Delimiter, ",".to_string()));
                    }
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col. invalid numerical: \"{}{}\".",
                            row, col, current_token, c
                        ),
                    });
                }
            }
            3 => {
                if c.is_ascii_digit() {
                    current_token.push(c);
                } else if is_whitespace(c) || c == ',' || i == chars.len() - 1 {
                    tokens.push(Token::new(row, col, TokenType::Double, current_token.clone()));
                    current_token.clear();
                    state = 0;
                    if c == ',' {
                        tokens.push(Token::new(row, col, TokenType::Delimiter, ",".to_string()));
                    }
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col. invalid numerical: \"{}{}\".",
                            row, col, current_token, c
                        ),
                    });
                }
            }
            4 => {
                if c != '"' {
                    if i == chars.len() - 1 {
                        return Err(LexError {
                            msg: format!(
                                "  token error at: {} row {} col. string uncompleted: \"{}\".",
                                row, col, current_token
                            ),
                        });
                    }
                    current_token.push(c);
                } else {
                    tokens.push(Token::new(
                        row,
                        col,
                        TokenType::String,
                        current_token.clone(),
                    ));
                    current_token.clear();
                    state = 0;
                }
            }
            5 => {
                if c.is_alphabetic() || c == '_' {
                    current_token.push(c);
                    state = 51;
                } else if c.is_ascii_digit() {
                    current_token.push(c);
                    state = 52;
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col. invalid address: \"{}{}\".",
                            row, col, current_token, c
                        ),
                    });
                }
            }
            51 => {
                if c.is_alphabetic() || c == '_' {
                    current_token.push(c);
                } else if c == ']' {
                    if contains_ic(REGISTERS, &current_token) {
                        tokens.push(Token::new(
                            row,
                            col,
                            TokenType::RegisterAddress,
                            current_token.to_lowercase(),
                        ));
                        current_token.clear();
                        state = 0;
                    } else {
                        return Err(LexError {
                            msg: format!(
                                "  token error at: {} row {} col. invalid address: \"{}\".",
                                row, col, current_token
                            ),
                        });
                    }
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col. invalid address: \"{}{}\".",
                            row, col, current_token, c
                        ),
                    });
                }
            }
            52 => {
                if c.is_ascii_digit() {
                    current_token.push(c);
                } else if c == ']' {
                    tokens.push(Token::new(
                        row,
                        col,
                        TokenType::NumericalAddress,
                        current_token.clone(),
                    ));
                    current_token.clear();
                    state = 0;
                } else {
                    return Err(LexError {
                        msg: format!(
                            "  token error at: {} row {} col. invalid address: \"{}{}\".",
                            row, col, current_token, c
                        ),
                    });
                }
            }
            _ => {
                return Err(LexError {
                    msg: format!("  token error at: {} row {} col.", row, col),
                });
            }
        }

        i += 1;
    }

    Ok(tokens)
}

// ---------------------------------------------------------------------------
// 语法分析
// ---------------------------------------------------------------------------

// 检查 opt 是否为合法的"数据单元"（可作为指令目标）：寄存器 / [寄存器] / [数值]
fn is_data_unit(t: &Token) -> bool {
    matches!(
        t.type_,
        TokenType::Register | TokenType::RegisterAddress | TokenType::NumericalAddress
    )
}

// 检查 opt 是否为合法的"数值来源"：数据单元 / 数字 / 字符串
fn is_value_source(t: &Token) -> bool {
    matches!(
        t.type_,
        TokenType::Register
            | TokenType::RegisterAddress
            | TokenType::NumericalAddress
            | TokenType::Long
            | TokenType::Double
            | TokenType::String
    )
}

// 检查 opt 是否可写：不能是 sp / flag
fn is_readonly(t: &Token) -> bool {
    t.type_ == TokenType::Register && (t.name == "sp" || t.name == "flag")
}

// 生成一条"指令语句"语法错误信息
fn syn_err(row: usize, col: i64, msg: &str) -> String {
    format!("  syntax error at: {} row {} col. {}", row, col, msg)
}

// 语法分析：把 token 流变成语句列表，并重定向跳转标签。
pub fn parsing(tokens: &[Token]) -> Result<Vec<Sentence>, ParseError> {
    let mut sentences: Vec<Sentence> = Vec::new();
    let mut labels: Vec<(String, usize)> = Vec::new();

    let mut i = 0usize;
    while i < tokens.len() {
        let token = &tokens[i];

        if token.type_ == TokenType::Label {
            sentences.push(Sentence::new(
                SentenceType::Label,
                token.clone(),
                None,
                None,
            ));
            labels.push((token.name.clone(), sentences.len() - 1));
            i += 1;
            continue;
        }

        if token.type_ != TokenType::Instruct {
            return Err(ParseError {
                msg: syn_err(
                    token.row,
                    token.col,
                    &format!("missing instruct: \"{}\".", token.name),
                ),
            });
        }

        let next_pos = parse_instruct(tokens, i, &mut sentences)?;
        i = next_pos;
    }

    // 重定向跳转标签：把 jmp/jnc 的操作数从标签名替换为语句序号
    for sentence in sentences.iter_mut() {
        if sentence.type_ == SentenceType::Instruct
            && (sentence.instruct.name == "jmp" || sentence.instruct.name == "jnc")
        {
            let opt1 = sentence.opt1.clone();
            let opt1 = match opt1 {
                Some(o) => o,
                None => {
                    return Err(ParseError {
                        msg: syn_err(sentence.instruct.row, sentence.instruct.col, "jump target missing."),
                    });
                }
            };
            let mut found = false;
            for (name, idx) in labels.iter() {
                if eq_ic(name, &opt1.name) {
                    found = true;
                    sentence.opt1 = Some(Token::new(
                        opt1.row,
                        opt1.col,
                        opt1.type_,
                        idx.to_string(),
                    ));
                    break;
                }
            }
            if !found {
                return Err(ParseError {
                    msg: syn_err(
                        opt1.row,
                        opt1.col,
                        &format!("missing label: \"{}\".", opt1.name),
                    ),
                });
            }
        }
    }

    Ok(sentences)
}

// 按指令名分发到对应的解析函数；返回下一条语句的 token 下标。
fn parse_instruct(
    tokens: &[Token],
    i: usize,
    sentences: &mut Vec<Sentence>,
) -> Result<usize, ParseError> {
    let name = tokens[i].name.as_str();
    match name {
        "mov" => parse_binary(tokens, i, sentences, "mov"),
        "add" => parse_binary(tokens, i, sentences, "add"),
        "sub" => parse_binary(tokens, i, sentences, "sub"),
        "mul" => parse_binary(tokens, i, sentences, "mul"),
        "div" => parse_div(tokens, i, sentences),
        "idv" => parse_idv(tokens, i, sentences),
        "mod" => parse_mod(tokens, i, sentences),
        "inc" => parse_unary(tokens, i, sentences, "inc"),
        "dec" => parse_unary(tokens, i, sentences, "dec"),
        "push" => parse_push(tokens, i, sentences),
        "pop" => parse_pop(tokens, i, sentences),
        "jmp" => parse_jump(tokens, i, sentences, "jmp"),
        "jnc" => parse_jump(tokens, i, sentences, "jnc"),
        "cmp" => parse_cmp(tokens, i, sentences),
        "int" => parse_int(tokens, i, sentences),
        _ => Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("missing instruct: \"{}\".", tokens[i].name),
            ),
        }),
    }
}

// 从 tokens[i..] 中取出 opt1 / 分隔符 / opt2 三连。
fn take_binary(tokens: &[Token], i: usize) -> Result<(Token, Token, Token), ParseError> {
    if tokens.len() - i < 4 {
        return Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("sentences is not complete: \"{}\".", tokens[i].name),
            ),
        });
    }
    let opt1 = tokens[i + 1].clone();
    let delimiter = tokens[i + 2].clone();
    let opt2 = tokens[i + 3].clone();

    if delimiter.type_ != TokenType::Delimiter {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("missing delimiter: \"{}\".", opt1.name),
            ),
        });
    }

    Ok((opt1, delimiter, opt2))
}

// 通用二元指令解析（mov/add/sub/mul）：校验目标可写 + 数值来源合法 + ds 必须 int。
fn parse_binary(
    tokens: &[Token],
    i: usize,
    sentences: &mut Vec<Sentence>,
    name: &str,
) -> Result<usize, ParseError> {
    let (opt1, _delim, opt2) = take_binary(tokens, i)?;

    if !is_data_unit(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} target error: \"{}\".", name, opt1.name),
            ),
        });
    }

    if is_readonly(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} is readonly.", opt1.name),
            ),
        });
    }

    if opt1.type_ == TokenType::Register && opt1.name == "ds" && opt2.type_ != TokenType::Long {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("ds must be int type."),
            ),
        });
    }

    if !is_value_source(&opt2) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} value error: \"{}\".", name, opt2.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        Some(opt2),
    ));
    Ok(i + 4)
}

// div：目标不能是 ds，opt2 若是字符串必须是可解析为数字。
fn parse_div(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    let (opt1, _delim, opt2) = take_binary(tokens, i)?;

    if !is_data_unit(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("div target error: \"{}\".", opt1.name),
            ),
        });
    }

    if is_readonly(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} is readonly.", opt1.name),
            ),
        });
    }

    if opt1.type_ == TokenType::Register && opt1.name == "ds" {
        return Err(ParseError {
            msg: syn_err(opt1.row, opt1.col, "ds can't div."),
        });
    }

    if !is_value_source(&opt2) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("div value error: \"{}\".", opt2.name),
            ),
        });
    } else if opt2.type_ == TokenType::String {
        if opt2.name.parse::<f64>().is_err() {
            return Err(ParseError {
                msg: syn_err(
                    opt1.row,
                    opt1.col,
                    &format!("div value error: \"{}\".", opt2.name),
                ),
            });
        }
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        Some(opt2),
    ));
    Ok(i + 4)
}

// idv：目标不能是 ds（与 div 不同，idv 允许 ds 为 opt1），opt2 若是字符串必须可解析。
fn parse_idv(
    tokens: &[Token],
    i: usize,
    sentences: &mut Vec<Sentence>,
) -> Result<usize, ParseError> {
    let (opt1, _delim, opt2) = take_binary(tokens, i)?;

    if !is_data_unit(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("idv target error: \"{}\".", opt1.name),
            ),
        });
    }

    if is_readonly(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} is readonly.", opt1.name),
            ),
        });
    }

    if !is_value_source(&opt2) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("idv value error: \"{}\".", opt2.name),
            ),
        });
    } else if opt2.type_ == TokenType::String {
        if opt2.name.parse::<f64>().is_err() {
            return Err(ParseError {
                msg: syn_err(
                    opt1.row,
                    opt1.col,
                    &format!("idv value error: \"{}\".", opt2.name),
                ),
            });
        }
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        Some(opt2),
    ));
    Ok(i + 4)
}

// mod：opt2 只能是数据单元或整数（不支持浮点/字符串）。
fn parse_mod(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    let (opt1, _delim, opt2) = take_binary(tokens, i)?;

    if !is_data_unit(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("mod target error: \"{}\".", opt1.name),
            ),
        });
    }

    if is_readonly(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} is readonly.", opt1.name),
            ),
        });
    }

    if opt1.type_ == TokenType::Register && opt1.name == "ds" && opt2.type_ != TokenType::Long {
        return Err(ParseError {
            msg: syn_err(opt1.row, opt1.col, "ds must be int type."),
        });
    }

    if !matches!(
        opt2.type_,
        TokenType::Register
            | TokenType::RegisterAddress
            | TokenType::NumericalAddress
            | TokenType::Long
    ) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("mod value error: \"{}\".", opt2.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        Some(opt2),
    ));
    Ok(i + 4)
}

// 一元指令解析（inc/dec）。
fn parse_unary(
    tokens: &[Token],
    i: usize,
    sentences: &mut Vec<Sentence>,
    name: &str,
) -> Result<usize, ParseError> {
    if tokens.len() - i < 2 {
        return Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("sentences is not complete: \"{}\".", tokens[i].name),
            ),
        });
    }
    let opt1 = tokens[i + 1].clone();

    if !is_data_unit(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} target error: \"{}\".", name, opt1.name),
            ),
        });
    }

    if is_readonly(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} is readonly.", opt1.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        None,
    ));
    Ok(i + 2)
}

// push：opt1 可以是数据单元或数字/字符串。
fn parse_push(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    if tokens.len() - i < 2 {
        return Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("sentences is not complete: \"{}\".", tokens[i].name),
            ),
        });
    }
    let opt1 = tokens[i + 1].clone();

    if !is_value_source(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("push target error: \"{}\".", opt1.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        None,
    ));
    Ok(i + 2)
}

// pop：可带数据单元操作数，也可以不带。
fn parse_pop(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    let mut opt1: Option<Token> = None;

    if tokens.len() - i >= 2 {
        let candidate = tokens[i + 1].clone();
        if is_data_unit(&candidate) {
            if is_readonly(&candidate) {
                return Err(ParseError {
                    msg: syn_err(
                        candidate.row,
                        candidate.col,
                        &format!("{} is readonly.", candidate.name),
                    ),
                });
            }
            opt1 = Some(candidate);
        }
    }

    let has_opt = opt1.is_some();
    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        opt1,
        None,
    ));
    Ok(i + if has_opt { 2 } else { 1 })
}

// jmp / jnc：目标必须是标签跳转引用。
fn parse_jump(
    tokens: &[Token],
    i: usize,
    sentences: &mut Vec<Sentence>,
    name: &str,
) -> Result<usize, ParseError> {
    if tokens.len() - i < 2 {
        return Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("sentences is not complete: \"{}\".", tokens[i].name),
            ),
        });
    }
    let opt1 = tokens[i + 1].clone();

    if opt1.type_ != TokenType::LabelJump {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("{} target error: \"{}\".", name, opt1.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        None,
    ));
    Ok(i + 2)
}

// cmp：两个操作数都可以是数据单元或数字/字符串。
fn parse_cmp(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    let (opt1, _delim, opt2) = take_binary(tokens, i)?;

    if !is_value_source(&opt1) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("cmp target error: \"{}\".", opt1.name),
            ),
        });
    }

    if !is_value_source(&opt2) {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("cmp value error: \"{}\".", opt2.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        Some(opt2),
    ));
    Ok(i + 4)
}

// int：操作数必须是整数。
fn parse_int(tokens: &[Token], i: usize, sentences: &mut Vec<Sentence>) -> Result<usize, ParseError> {
    if tokens.len() - i < 2 {
        return Err(ParseError {
            msg: syn_err(
                tokens[i].row,
                tokens[i].col,
                &format!("sentences is not complete: \"{}\".", tokens[i].name),
            ),
        });
    }
    let opt1 = tokens[i + 1].clone();

    if opt1.type_ != TokenType::Long {
        return Err(ParseError {
            msg: syn_err(
                opt1.row,
                opt1.col,
                &format!("long number error: \"{}\".", opt1.name),
            ),
        });
    }

    sentences.push(Sentence::new(
        SentenceType::Instruct,
        tokens[i].clone(),
        Some(opt1),
        None,
    ));
    Ok(i + 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_comment() {
        let src = "# this is a comment\nmov ax, 1 # trailing comment\n";
        let tokens = lexical_analysis(src).unwrap();
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].type_, TokenType::Instruct);
        assert_eq!(tokens[0].name, "mov");
        assert_eq!(tokens[3].type_, TokenType::Long);
        assert_eq!(tokens[3].name, "1");
    }

    #[test]
    fn test_underscore_label() {
        let src = "loop_a_b: mov cx, 5\njmp loop_a_b\n";
        let tokens = lexical_analysis(src).unwrap();
        let sentences = parsing(&tokens).unwrap();
        assert_eq!(sentences.len(), 3);
        assert_eq!(sentences[0].type_, SentenceType::Label);
        assert_eq!(sentences[1].type_, SentenceType::Instruct);
        assert_eq!(sentences[2].type_, SentenceType::Instruct);
        // jmp 的 opt1 已被重定向为语句序号
        let jump = &sentences[2];
        assert_eq!(jump.opt1.as_ref().unwrap().name, "0");
    }

    #[test]
    fn test_fib() {
        let src = "mov cx, 100\nmov ax, 0\nmov bx, 1\nloop:\nadd ax, bx\ninc bx\ndec cx\njnc loop\npush ax\nint 10\n";
        let tokens = lexical_analysis(src).unwrap();
        let sentences = parsing(&tokens).unwrap();
        assert_eq!(sentences.len(), 10);
    }
}
