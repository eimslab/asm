// 语句类型定义。

use crate::token::Token;

// 语句类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceType {
    /// 标签声明
    Label = 1,
    /// 含指令的语句
    Instruct = 2,
}

// 一条语句（标签或指令）。
#[derive(Debug, Clone)]
pub struct Sentence {
    pub type_: SentenceType,
    pub instruct: Token,
    pub opt1: Option<Token>,
    pub opt2: Option<Token>,
}

impl Sentence {
    pub fn new(
        type_: SentenceType,
        instruct: Token,
        opt1: Option<Token>,
        opt2: Option<Token>,
    ) -> Sentence {
        Sentence { type_, instruct, opt1, opt2 }
    }
}
