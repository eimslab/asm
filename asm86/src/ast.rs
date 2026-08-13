// 抽象语法结构：寄存器、操作数、语句、程序。

// 寄存器：8 位通用、16 位通用、段寄存器。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reg {
    // 8 位
    AL,
    CL,
    DL,
    BL,
    AH,
    CH,
    DH,
    BH,
    // 16 位通用（顺序与 8086 modr/m 编码一致）
    AX,
    CX,
    DX,
    BX,
    SP,
    BP,
    SI,
    DI,
    // 段寄存器
    ES,
    CS,
    SS,
    DS,
}

impl Reg {
    /// 名字 → Reg。
    pub fn from_name(s: &str) -> Option<Reg> {
        let s = s.to_ascii_lowercase();
        Some(match s.as_str() {
            "al" => Reg::AL,
            "cl" => Reg::CL,
            "dl" => Reg::DL,
            "bl" => Reg::BL,
            "ah" => Reg::AH,
            "ch" => Reg::CH,
            "dh" => Reg::DH,
            "bh" => Reg::BH,
            "ax" => Reg::AX,
            "cx" => Reg::CX,
            "dx" => Reg::DX,
            "bx" => Reg::BX,
            "sp" => Reg::SP,
            "bp" => Reg::BP,
            "si" => Reg::SI,
            "di" => Reg::DI,
            "es" => Reg::ES,
            "cs" => Reg::CS,
            "ss" => Reg::SS,
            "ds" => Reg::DS,
            _ => return None,
        })
    }

    /// 是否为 8 位寄存器。
    pub fn is_byte(self) -> bool {
        matches!(
            self,
            Reg::AL | Reg::CL | Reg::DL | Reg::BL | Reg::AH | Reg::CH | Reg::DH | Reg::BH
        )
    }

    /// 是否为段寄存器。
    pub fn is_segment(self) -> bool {
        matches!(self, Reg::ES | Reg::CS | Reg::SS | Reg::DS)
    }
}

// 操作数尺寸。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    Byte,
    Word,
    Dword,
    /// 未显式指定，需根据上下文推断
    #[default]
    Auto,
}

impl Size {
    pub fn bytes(self) -> u32 {
        match self {
            Size::Byte | Size::Auto => 1,
            Size::Word => 2,
            Size::Dword => 4,
        }
    }
}

// 已解析的操作数。
#[derive(Debug, Clone)]
pub enum Operand {
    /// 立即数（数字、单字符、OFFSET 结果、EQU 常量、跳转目标索引）
    Imm(i32),
    /// 字符串字面量（仅用于 db/dw 数据定义）
    Str(String),
    /// 寄存器
    Reg(Reg),
    /// 内存：尺寸、段超越、基址、变址、位移
    Mem {
        size: Size,
        seg: Option<Reg>,
        base: Option<Reg>,
        index: Option<Reg>,
        disp: i32,
    },
    /// Irvine 内置例程（仅作为 call 的目标）
    Irvine(String),
}

// 一条语句：代码标签或指令。
#[derive(Debug, Clone)]
pub enum Stmt {
    Label(String),
    Instr {
        mnem: String,
        op1: Option<Operand>,
        op2: Option<Operand>,
        line: usize,
    },
}

// 数据初始化项：(段内偏移, 字节)。
#[derive(Debug, Clone)]
pub struct DataInit {
    pub offset: u32,
    pub bytes: Vec<u8>,
}

// 解析后的完整程序。
#[derive(Debug, Clone)]
pub struct Program {
    pub stmts: Vec<Stmt>,
    pub data: Vec<DataInit>,
    pub entry: usize,
    pub data_seg: u16,
    pub stack_seg: u16,
    pub stack_top: u16,
}
