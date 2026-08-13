// 词法单元类型定义。

// Token 类型。数值与 C# 版保持一致，方便对照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    /// 指令关键字 mov/add/...
    Instruct = 11,
    /// 寄存器 ax/bx/.../flag
    Register = 12,
    /// 标签声明  loop:
    Label = 13,
    /// 标签跳转目标  jmp loop
    LabelJump = 14,
    /// 整数
    Long = 2,
    /// 浮点数
    Double = 3,
    /// 字符串
    String = 4,
    /// 寄存器地址 [bx]
    RegisterAddress = 51,
    /// 数值地址 [5]
    NumericalAddress = 52,
    /// 逗号分隔符
    Delimiter = 8,
}

// 一个词法单元。
#[derive(Debug, Clone)]
pub struct Token {
    pub row: usize,
    pub col: i64,
    pub type_: TokenType,
    pub name: String,
}

impl Token {
    pub fn new(row: usize, col: i64, type_: TokenType, name: String) -> Token {
        Token { row, col, type_, name }
    }
}
