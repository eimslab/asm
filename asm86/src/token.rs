// 词法单元类型定义（MASM/TASM 风格 8086 汇编）。

// Token 类型。数值仅用于调试对照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    /// 标识符：指令助记符、寄存器、变量名、标签名、伪指令、DUP/PTR/OFFSET/EQU 等
    Ident = 11,
    /// 整数常量（十进制已归一化），name 存十进制字符串
    Number = 2,
    /// 字符串字面量（'...' 或 "..."）
    String = 4,
    /// 逗号
    Comma = 8,
    /// 冒号
    Colon = 9,
    /// [
    LBracket = 51,
    /// ]
    RBracket = 52,
    /// +
    Plus = 61,
    /// -
    Minus = 62,
    /// *
    Star = 63,
    /// /
    Slash = 64,
    /// (
    LParen = 71,
    /// )
    RParen = 72,
    /// ?  未初始化数据
    Question = 81,
    /// $  当前地址计数器
    Dollar = 82,
    /// 行分隔符
    Newline = 90,
}

// 一个词法单元。
#[derive(Debug, Clone)]
pub struct Token {
    pub row: usize,
    pub type_: TokenType,
    pub name: String,
}

impl Token {
    pub fn new(row: usize, type_: TokenType, name: String) -> Token {
        Token { row, type_, name }
    }
}
