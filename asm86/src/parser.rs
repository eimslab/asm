// 语法分析 + 数据布局 + 两遍符号解析。
//
// 支持：
//   - 段伪指令：.model/.stack/.data/.code/.8086/.8087/.186/.286/assume/org/end/.exit
//   - 过程：name proc [far/near] / name endp / endp
//   - 数据定义：db/dw/dd，初值可为 数字 / 字符串(db) / ? / count dup(...)
//   - 常量：name equ 数值
//   - 指令：0~2 个操作数；操作数可为 寄存器 / 立即数 / 内存([base+index+disp], 段超越, byte/word/dword ptr) / OFFSET name / 代码标签
//   - 内存操作数支持的基址/变址寄存器：BX/BP（基址）、SI/DI（变址）

use crate::ast::*;
use crate::token::{Token, TokenType};

// 段寄存器固定初值（phys = seg<<4）。
pub const DATA_SEG: u16 = 0x0100; // phys 0x01000
pub const STACK_SEG: u16 = 0x0300; // phys 0x03000
pub const STACK_TOP: u16 = 0xFFFE;

// Irvine 内置例程名（小写）。
pub const IRVINE: &[&str] = &[
    "readint",
    "readdec",
    "readhex",
    "readchar",
    "readstring",
    "writeint",
    "writedec",
    "writehex",
    "writechar",
    "writestring",
    "crlf",
    "clrscr",
    "dumpregs",
    "waitmsg",
    "stringlength",
];

// 已知指令助记符（小写）。
const MNEMONICS: &[&str] = &[
    "mov", "push", "pop", "xchg", "lea", "pushf", "popf", "lahf", "sahf",
    "add", "adc", "sub", "sbb", "inc", "dec", "neg", "cmp",
    "mul", "imul", "div", "idiv", "cbw", "cwd",
    "and", "or", "xor", "not", "test",
    "shl", "sal", "shr", "sar", "rol", "ror", "rcl", "rcr",
    "clc", "stc", "cmc", "cld", "std", "cli", "sti",
    "jmp",
    "je", "jz", "jne", "jnz",
    "jg", "jnle", "jge", "jnl", "jl", "jnge", "jle", "jng",
    "ja", "jnbe", "jae", "jnb", "jnc", "jb", "jc", "jnae", "jbe", "jna",
    "jo", "jno", "js", "jns", "jp", "jpe", "jnp", "jpo",
    "jcxz",
    "loop", "loope", "loopz", "loopne", "loopnz",
    "call", "ret",
    "int", "nop", "hlt",
];

fn contains_ic(list: &[&str], s: &str) -> bool {
    list.iter().any(|x| x.eq_ignore_ascii_case(s))
}

#[derive(Debug)]
pub struct ParseError {
    pub msg: String,
}

fn syn_err(row: usize, msg: &str) -> ParseError {
    ParseError {
        msg: format!("  syntax error at line {}. {}", row, msg),
    }
}

#[derive(Debug)]
enum SegMode {
    Code,
    Data,
}

// 原始（未解析）操作数。
#[derive(Debug, Clone)]
enum RawOperand {
    Imm(i32),
    Str(String),
    Name(String),
    Offset(String),
    Reg(Reg),
    Mem {
        size: Size,
        seg: Option<Reg>,
        base: Option<Reg>,
        index: Option<Reg>,
        disp: i32,
        vars: Vec<String>,
    },
}

// 按顶层（括号/方括号外）逗号切分操作数。
fn split_top_commas(tokens: &[Token]) -> Vec<Vec<Token>> {
    let mut depth = 0i32;
    let mut groups: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    for t in tokens {
        match t.type_ {
            TokenType::LBracket | TokenType::LParen => depth += 1,
            TokenType::RBracket | TokenType::RParen => depth -= 1,
            _ => {}
        }
        if t.type_ == TokenType::Comma && depth == 0 {
            groups.push(std::mem::take(&mut cur));
        } else {
            cur.push(t.clone());
        }
    }
    if !cur.is_empty() || !groups.is_empty() {
        groups.push(cur);
    }
    groups
}

fn tok_num(t: &Token) -> Result<i32, ParseError> {
    t.name
        .parse::<i32>()
        .map_err(|_| syn_err(t.row, &format!("invalid number: \"{}\".", t.name)))
}

// 解析单个操作数 token 切片为 RawOperand。
fn parse_operand(toks: &[Token]) -> Result<RawOperand, ParseError> {
    if toks.is_empty() {
        return Err(syn_err(0, "empty operand."));
    }
    let row = toks[0].row;

    // 前导符号 + 数字
    if toks[0].type_ == TokenType::Plus || toks[0].type_ == TokenType::Minus {
        if toks.len() < 2 || toks[1].type_ != TokenType::Number {
            return Err(syn_err(row, "expected number after sign."));
        }
        let sign = if toks[0].type_ == TokenType::Minus { -1 } else { 1 };
        return Ok(RawOperand::Imm(sign * tok_num(&toks[1])?));
    }

    let mut idx = 0usize;
    let mut forced_size: Option<Size> = None;

    // OFFSET name
    if toks[0].type_ == TokenType::Ident && toks[0].name == "offset" {
        if toks.len() < 2 || toks[1].type_ != TokenType::Ident {
            return Err(syn_err(row, "offset must be followed by a name."));
        }
        return Ok(RawOperand::Offset(toks[1].name.clone()));
    }

    // byte/word/dword ptr  尺寸前缀
    if toks[0].type_ == TokenType::Ident
        && matches!(toks[0].name.as_str(), "byte" | "word" | "dword")
        && toks.len() >= 2
        && toks[1].type_ == TokenType::Ident
        && toks[1].name == "ptr"
    {
        forced_size = Some(match toks[0].name.as_str() {
            "byte" => Size::Byte,
            "word" => Size::Word,
            _ => Size::Dword,
        });
        idx = 2;
    }

    let rest = &toks[idx..];
    if rest.is_empty() {
        return Err(syn_err(row, "missing operand after ptr."));
    }

    // 段超越 + 内存： es:[di]
    if rest[0].type_ == TokenType::Ident
        && rest.len() >= 3
        && rest[1].type_ == TokenType::Colon
        && rest[2].type_ == TokenType::LBracket
    {
        let seg = Reg::from_name(&rest[0].name)
            .ok_or_else(|| syn_err(row, &format!("invalid segment register: \"{}\".", rest[0].name)))?;
        if !seg.is_segment() {
            return Err(syn_err(row, &format!("\"{}\" is not a segment register.", rest[0].name)));
        }
        let inner = extract_bracket(rest)?;
        let mut m = parse_mem_inner(&inner, row)?;
        m.seg = Some(seg);
        if let Some(s) = forced_size {
            m.size = s;
        }
        return Ok(RawOperand::Mem {
            size: m.size,
            seg: m.seg,
            base: m.base,
            index: m.index,
            disp: m.disp,
            vars: m.vars,
        });
    }

    // [ ... ]
    if rest[0].type_ == TokenType::LBracket {
        let inner = extract_bracket(rest)?;
        let mut m = parse_mem_inner(&inner, row)?;
        if let Some(s) = forced_size {
            m.size = s;
        }
        return Ok(RawOperand::Mem {
            size: m.size,
            seg: m.seg,
            base: m.base,
            index: m.index,
            disp: m.disp,
            vars: m.vars,
        });
    }

    // 数字
    if rest[0].type_ == TokenType::Number {
        if let Some(_) = forced_size {
            // word ptr 5  无意义但容错
        }
        return Ok(RawOperand::Imm(tok_num(&rest[0])?));
    }

    // 字符串
    if rest[0].type_ == TokenType::String {
        let s = &rest[0].name;
        let bytes = s.as_bytes();
        if bytes.len() == 1 {
            return Ok(RawOperand::Imm(bytes[0] as i32));
        }
        return Ok(RawOperand::Str(s.clone()));
    }

    // 标识符
    if rest[0].type_ == TokenType::Ident {
        if let Some(r) = Reg::from_name(&rest[0].name) {
            if forced_size.is_some() {
                return Err(syn_err(row, "ptr cannot apply to a register."));
            }
            return Ok(RawOperand::Reg(r));
        }
        // 裸变量名（带 ptr）→ 内存
        if let Some(s) = forced_size {
            return Ok(RawOperand::Mem {
                size: s,
                seg: None,
                base: None,
                index: None,
                disp: 0,
                vars: vec![rest[0].name.clone()],
            });
        }
        return Ok(RawOperand::Name(rest[0].name.clone()));
    }

    Err(syn_err(row, &format!("invalid operand: \"{}\".", rest[0].name)))
}

// 取出 [...] 的内部 token（rest[0] 必须是 LBracket）。
fn extract_bracket(rest: &[Token]) -> Result<Vec<Token>, ParseError> {
    let row = rest[0].row;
    if rest.last().map_or(true, |t| t.type_ != TokenType::RBracket) {
        return Err(syn_err(row, "missing ']'."));
    }
    Ok(rest[1..rest.len() - 1].to_vec())
}

#[derive(Default)]
struct MemRaw {
    size: Size,
    seg: Option<Reg>,
    base: Option<Reg>,
    index: Option<Reg>,
    disp: i32,
    vars: Vec<String>,
}
fn parse_mem_inner(inner: &[Token], row: usize) -> Result<MemRaw, ParseError> {
    let mut m = MemRaw {
        size: Size::Auto,
        seg: None,
        base: None,
        index: None,
        disp: 0,
        vars: Vec::new(),
    };
    let mut i = 0usize;
    // 段超越
    if inner.len() >= 2
        && inner[0].type_ == TokenType::Ident
        && inner[1].type_ == TokenType::Colon
    {
        let r = Reg::from_name(&inner[0].name)
            .ok_or_else(|| syn_err(row, &format!("invalid segment register: \"{}\".", inner[0].name)))?;
        if !r.is_segment() {
            return Err(syn_err(row, &format!("\"{}\" is not a segment register.", inner[0].name)));
        }
        m.seg = Some(r);
        i = 2;
    }
    // 项的累加（支持 + / - 分隔）
    let mut sign: i32 = 1;
    while i < inner.len() {
        let t = &inner[i];
        match t.type_ {
            TokenType::Plus => {
                sign = 1;
                i += 1;
            }
            TokenType::Minus => {
                sign = -1;
                i += 1;
            }
            TokenType::Ident => {
                if let Some(r) = Reg::from_name(&t.name) {
                    if matches!(r, Reg::BX | Reg::BP) {
                        if m.base.is_some() {
                            return Err(syn_err(row, "multiple base registers in memory operand."));
                        }
                        m.base = Some(r);
                    } else if matches!(r, Reg::SI | Reg::DI) {
                        if m.index.is_some() {
                            return Err(syn_err(row, "multiple index registers in memory operand."));
                        }
                        m.index = Some(r);
                    } else {
                        return Err(syn_err(row, &format!("invalid register in memory: \"{}\".", t.name)));
                    }
                    if sign < 0 {
                        return Err(syn_err(row, "register cannot have negative sign."));
                    }
                    i += 1;
                } else {
                    // 变量名
                    if sign < 0 {
                        return Err(syn_err(row, "variable cannot have negative sign."));
                    }
                    m.vars.push(t.name.clone());
                    i += 1;
                }
            }
            TokenType::Number => {
                m.disp += sign * tok_num(t)?;
                i += 1;
            }
            TokenType::Dollar => {
                // current location（在数据上下文由调用方修正），此处忽略
                i += 1;
            }
            _ => return Err(syn_err(row, &format!("invalid token in memory operand: \"{}\".", t.name))),
        }
        // 仅在遇到 +/- 时改变 sign；相邻项之间默认 +
        if i < inner.len()
            && inner[i].type_ != TokenType::Plus
            && inner[i].type_ != TokenType::Minus
        {
            sign = 1;
        }
    }
    Ok(m)
}

// 解析数据初值项，返回字节序列。
fn eval_data_items(tokens: &[Token], size: Size, loc: u32) -> Result<Vec<u8>, ParseError> {
    let row = tokens.first().map_or(0, |t| t.row);
    let groups = split_top_commas(tokens);
    let mut bytes = Vec::new();
    for g in &groups {
        if g.is_empty() {
            continue;
        }
        bytes.extend(eval_one_item(g, size, loc, row)?);
    }
    Ok(bytes)
}

fn encode_number(v: i64, size: Size) -> Vec<u8> {
    let n = size.bytes() as usize;
    let mut uv = v as u64;
    match size {
        Size::Byte => uv &= 0xFF,
        Size::Word => uv &= 0xFFFF,
        Size::Dword => uv &= 0xFFFFFFFF,
        Size::Auto => uv &= 0xFFFF,
    }
    let all = uv.to_le_bytes();
    all[..n].to_vec()
}

fn eval_one_item(g: &[Token], size: Size, loc: u32, row: usize) -> Result<Vec<u8>, ParseError> {
    // count dup ( items )
    if g.len() >= 4
        && g[0].type_ == TokenType::Number
        && g[1].type_ == TokenType::Ident
        && g[1].name == "dup"
        && g[2].type_ == TokenType::LParen
        && g.last().map_or(false, |t| t.type_ == TokenType::RParen)
    {
        let count = tok_num(&g[0])? as i64;
        if count < 0 {
            return Err(syn_err(row, "dup count must be non-negative."));
        }
        let inside = &g[3..g.len() - 1];
        let unit = eval_data_items(inside, size, loc)?;
        let mut out = Vec::new();
        for _ in 0..count {
            out.extend_from_slice(&unit);
        }
        return Ok(out);
    }
    // ?
    if g.len() == 1 && g[0].type_ == TokenType::Question {
        return Ok(vec![0u8; size.bytes() as usize]);
    }
    if g[0].type_ == TokenType::Number {
        return Ok(encode_number(tok_num(&g[0])? as i64, size));
    }
    if g[0].type_ == TokenType::String {
        if size != Size::Byte {
            return Err(syn_err(row, "string initializer only allowed in db."));
        }
        return Ok(g[0].name.clone().into_bytes());
    }
    if g[0].type_ == TokenType::Dollar {
        return Ok(encode_number(loc as i64, size));
    }
    Err(syn_err(row, &format!("invalid data initializer: \"{}\".", g[0].name)))
}

// 把逻辑行（已去 Newline）按指令解析。
fn parse_instr_line(toks: &[Token]) -> Result<(String, Option<RawOperand>, Option<RawOperand>), ParseError> {
    let mnem = toks[0].name.clone();
    if !contains_ic(MNEMONICS, &mnem) {
        return Err(syn_err(toks[0].row, &format!("unknown instruction: \"{}\".", mnem)));
    }
    let rest = &toks[1..];
    if rest.is_empty() {
        return Ok((mnem, None, None));
    }
    let groups = split_top_commas(rest);
    let op1 = if groups.len() >= 1 && !groups[0].is_empty() {
        Some(parse_operand(&groups[0])?)
    } else {
        None
    };
    let op2 = if groups.len() >= 2 && !groups[1].is_empty() {
        Some(parse_operand(&groups[1])?)
    } else {
        None
    };
    if groups.len() >= 3 {
        return Err(syn_err(toks[0].row, "too many operands."));
    }
    Ok((mnem, op1, op2))
}

// 解析整段程序。
pub fn parse_program(tokens: &[Token]) -> Result<Program, ParseError> {
    // 切分为逻辑行
    let mut lines: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    for t in tokens {
        if t.type_ == TokenType::Newline {
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(t.clone());
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }

    let mut seg = SegMode::Code;
    let mut data_offset: u32 = 0;
    let mut data_syms: std::collections::HashMap<String, (u32, Size)> = std::collections::HashMap::new();
    let mut equ_syms: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
    let mut data_init: Vec<DataInit> = Vec::new();
    let mut code_labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut raw_stmts: Vec<(String, Option<RawOperand>, Option<RawOperand>, usize)> = Vec::new();
    let mut entry_label: Option<String> = None;
    let mut saw_end = false;

    for line in &lines {
        if saw_end {
            break;
        }
        if line.is_empty() {
            continue;
        }
        let first = &line[0];
        let row = first.row;

        // 伪指令（以 . 开头）或关键字
        if first.type_ == TokenType::Ident {
            match first.name.as_str() {
                ".model" | ".stack" | ".8086" | ".8087" | ".186" | ".286" | "assume" => continue,
                ".data" | ".data?" => {
                    seg = SegMode::Data;
                    continue;
                }
                ".code" => {
                    seg = SegMode::Code;
                    continue;
                }
                ".exit" => {
                    raw_stmts.push(("hlt".to_string(), None, None, row));
                    continue;
                }
                "org" => {
                    // org 数值
                    if line.len() >= 2 && line[1].type_ == TokenType::Number {
                        data_offset = tok_num(&line[1])? as u32;
                    }
                    continue;
                }
                "end" => {
                    if line.len() >= 2 && line[1].type_ == TokenType::Ident {
                        entry_label = Some(line[1].name.clone());
                    }
                    saw_end = true;
                    continue;
                }
                _ => {}
            }
        }

        // name proc [far/near]  →  定义代码标签
        if line.len() >= 2
            && line[0].type_ == TokenType::Ident
            && line[1].type_ == TokenType::Ident
            && line[1].name == "proc"
        {
            let name = line[0].name.clone();
            if code_labels.contains_key(&name) {
                return Err(syn_err(row, &format!("label \"{}\" redefined.", name)));
            }
            code_labels.insert(name.clone(), raw_stmts.len());
            raw_stmts.push(("@label".to_string(), None, None, row)); // 占位，后面转 Label
            // 标签占位单独处理：用特殊助记符标记
            code_labels.insert(name, raw_stmts.len() - 1);
            continue;
        }
        if first.type_ == TokenType::Ident && (first.name == "endp" || first.name == "ends") {
            continue;
        }

        // EQU：name equ 数值
        if line.len() >= 3
            && line[0].type_ == TokenType::Ident
            && line[1].type_ == TokenType::Ident
            && line[1].name == "equ"
        {
            // 第三个起为数值（可能带符号）
            if line[2].type_ == TokenType::Number {
                equ_syms.insert(line[0].name.clone(), tok_num(&line[2])?);
                continue;
            } else if line[2].type_ == TokenType::Minus && line.len() >= 4 && line[3].type_ == TokenType::Number {
                equ_syms.insert(line[0].name.clone(), -tok_num(&line[3])?);
                continue;
            } else if line[2].type_ == TokenType::Ident {
                // 引用另一个 equ
                if let Some(v) = equ_syms.get(&line[2].name) {
                    equ_syms.insert(line[0].name.clone(), *v);
                    continue;
                }
            }
            return Err(syn_err(row, "equ value must be a number."));
        }

        // 数据定义：[name] db/dw/dd ...
        if matches!(seg, SegMode::Data) {
            let (name, ty_idx, items_idx) = if line.len() >= 2
                && line[1].type_ == TokenType::Ident
                && matches!(line[1].name.as_str(), "db" | "dw" | "dd")
            {
                (Some(line[0].name.clone()), 1usize, 2usize)
            } else if first.type_ == TokenType::Ident
                && matches!(first.name.as_str(), "db" | "dw" | "dd")
            {
                (None, 0usize, 1usize)
            } else {
                // 数据段中非数据定义：可能是标签（无冒号）或 EQU，已处理；否则报错
                // 容错：跳过
                return Err(syn_err(row, &format!("invalid statement in .DATA: \"{}\".", first.name)));
            };
            let size = match line[ty_idx].name.as_str() {
                "db" => Size::Byte,
                "dw" => Size::Word,
                _ => Size::Dword,
            };
            if let Some(n) = &name {
                if data_syms.contains_key(n) {
                    return Err(syn_err(row, &format!("variable \"{}\" redefined.", n)));
                }
                data_syms.insert(n.clone(), (data_offset, size));
            }
            let items = &line[items_idx..];
            let bytes = eval_data_items(items, size, data_offset)?;
            let n = bytes.len();
            if !bytes.is_empty() {
                data_init.push(DataInit { offset: data_offset, bytes });
            }
            data_offset += n as u32;
            continue;
        }

        // 代码段
        // 标签：ident :
        let mut toks_ref: &[Token] = line.as_slice();
        if line.len() >= 2
            && line[0].type_ == TokenType::Ident
            && line[1].type_ == TokenType::Colon
        {
            let name = line[0].name.clone();
            if code_labels.contains_key(&name) {
                return Err(syn_err(row, &format!("label \"{}\" redefined.", name)));
            }
            code_labels.insert(name, raw_stmts.len());
            raw_stmts.push(("@label".to_string(), None, None, row));
            toks_ref = &line[2..];
            if toks_ref.is_empty() {
                continue;
            }
        }
        // 指令
        if toks_ref[0].type_ != TokenType::Ident {
            return Err(syn_err(row, &format!("expected instruction: \"{}\".", toks_ref[0].name)));
        }
        let (mnem, op1, op2) = parse_instr_line(toks_ref)?;
        raw_stmts.push((mnem, op1, op2, row));
    }

    // 第二遍：解析操作数符号
    let resolve_name = |name: &str| -> Result<RawOperand, ParseError> {
        if name == "@data" || name == "@data?" {
            return Ok(RawOperand::Imm(DATA_SEG as i32));
        }
        if name == "@code" {
            return Ok(RawOperand::Imm(0));
        }
        if let Some(&idx) = code_labels.get(name) {
            return Ok(RawOperand::Imm(idx as i32));
        }
        if let Some(&(off, sz)) = data_syms.get(name) {
            return Ok(RawOperand::Mem {
                size: sz,
                seg: None,
                base: None,
                index: None,
                disp: off as i32,
                vars: vec![],
            });
        }
        if let Some(&v) = equ_syms.get(name) {
            return Ok(RawOperand::Imm(v));
        }
        if contains_ic(IRVINE, name) {
            return Ok(RawOperand::Name(format!("__irvine__{}", name)));
        }
        Err(syn_err(0, &format!("undefined symbol: \"{}\".", name)))
    };

    let resolve_op = |rop: &RawOperand| -> Result<Operand, ParseError> {
        Ok(match rop {
            RawOperand::Imm(v) => Operand::Imm(*v),
            RawOperand::Str(s) => Operand::Str(s.clone()),
            RawOperand::Reg(r) => Operand::Reg(*r),
            RawOperand::Offset(name) => {
                if let Some(&(off, _)) = data_syms.get(name) {
                    Operand::Imm(off as i32)
                } else if let Some(&v) = equ_syms.get(name) {
                    Operand::Imm(v)
                } else {
                    return Err(syn_err(0, &format!("offset of undefined symbol: \"{}\".", name)));
                }
            }
            RawOperand::Name(n) => {
                let resolved = resolve_name(n)?;
                match resolved {
                    RawOperand::Imm(v) => Operand::Imm(v),
                    RawOperand::Mem {
                        size,
                        seg,
                        base,
                        index,
                        disp,
                        vars: _,
                    } => Operand::Mem { size, seg, base, index, disp },
                    RawOperand::Name(irv) if irv.starts_with("__irvine__") => {
                        Operand::Irvine(irv["__irvine__".len()..].to_string())
                    }
                    _ => return Err(syn_err(0, "unexpected resolved operand.")),
                }
            }
            RawOperand::Mem {
                size,
                seg,
                base,
                index,
                disp,
                vars,
            } => {
                let mut disp = *disp;
                let mut size = *size;
                for v in vars {
                    if let Some(&(off, sz)) = data_syms.get(v) {
                        disp += off as i32;
                        if size == Size::Auto {
                            size = sz;
                        }
                    } else if let Some(&val) = equ_syms.get(v) {
                        disp += val;
                    } else {
                        return Err(syn_err(0, &format!("undefined symbol: \"{}\".", v)));
                    }
                }
                Operand::Mem {
                    size,
                    seg: *seg,
                    base: *base,
                    index: *index,
                    disp,
                }
            }
        })
    };

    let mut stmts: Vec<Stmt> = Vec::new();
    // 建立 原始下标 → stmts 下标（二者同步增长）
    for (mnem, op1, op2, row) in &raw_stmts {
        if mnem == "@label" {
            // 占位已在 code_labels 中记录为旧下标；这里转成真实 Label stmt
            stmts.push(Stmt::Label(String::new()));
            continue;
        }
        let o1 = match op1 {
            Some(o) => Some(resolve_op(o)?),
            None => None,
        };
        let o2 = match op2 {
            Some(o) => Some(resolve_op(o)?),
            None => None,
        };
        stmts.push(Stmt::Instr {
            mnem: mnem.clone(),
            op1: o1,
            op2: o2,
            line: *row,
        });
    }

    // 修正 code_labels：把 Label 占位下标对应到 stmts 中实际的 Label 位置。
    // 由于占位与 stmts 一一对应且 @label 占位也对应一个 Stmt::Label，下标一致，无需重映射。

    // 填充 Label 名字：重新扫描 raw_stmts，找出 @label 占位所在的名字
    // （code_labels 已 name→index；index 指向 stmts 中的 Label）
    {
        // 反向：index → name
        let mut idx_to_name: std::collections::HashMap<usize, String> = std::collections::HashMap::new();
        for (name, &idx) in code_labels.iter() {
            idx_to_name.insert(idx, name.clone());
        }
        for (i, s) in stmts.iter_mut().enumerate() {
            if let Stmt::Label(n) = s {
                if let Some(name) = idx_to_name.get(&i) {
                    *n = name.clone();
                }
            }
        }
    }

    // 入口
    let entry = match &entry_label {
        Some(lbl) => match code_labels.get(lbl) {
            Some(&idx) => idx,
            None => {
                return Err(syn_err(0, &format!("entry label not found: \"{}\".", lbl)));
            }
        },
        None => 0,
    };

    Ok(Program {
        stmts,
        data: data_init,
        entry,
        data_seg: DATA_SEG,
        stack_seg: STACK_SEG,
        stack_top: STACK_TOP,
    })
}
