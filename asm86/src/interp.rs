// 解释执行器：CPU 状态、1MB 内存、标志位、全部指令执行、DOS int 21h、Irvine 例程。

use std::io::Write;

use crate::ast::*;
use crate::parser::{IRVINE, STACK_SEG, STACK_TOP};

#[derive(Debug)]
pub struct RuntimeError {
    pub msg: String,
}

fn rt(line: usize, msg: &str) -> RuntimeError {
    RuntimeError {
        msg: format!("  runtime error at line {}. {}", line, msg),
    }
}

fn mask(size: Size) -> u32 {
    match size {
        Size::Byte => 0xFF,
        Size::Word => 0xFFFF,
        Size::Dword => 0xFFFFFFFF,
        Size::Auto => 0xFFFF,
    }
}

fn bits_of(size: Size) -> u32 {
    match size {
        Size::Byte => 8,
        Size::Word => 16,
        Size::Dword => 32,
        Size::Auto => 16,
    }
}

fn parity8(v: u8) -> bool {
    let v = v & 0xFF;
    let mut c = 0;
    let mut x = v;
    while x != 0 {
        c += x & 1;
        x >>= 1;
    }
    c % 2 == 0
}

pub struct Cpu {
    pub mem: Vec<u8>,
    // 16 位通用寄存器
    ax: u16,
    cx: u16,
    dx: u16,
    bx: u16,
    sp: u16,
    bp: u16,
    si: u16,
    di: u16,
    // 段寄存器
    es: u16,
    cs: u16,
    ss: u16,
    ds: u16,
    // 标志位
    cf: bool,
    pf: bool,
    af: bool,
    zf: bool,
    sf: bool,
    tf: bool,
    df: bool,
    of: bool,
    // 内部 CALL/RET 返回栈（指令下标）
    call_stack: Vec<usize>,
    ip: usize,
    pub halted: bool,
}

impl Cpu {
    pub fn new() -> Cpu {
        let mut c = Cpu {
            mem: vec![0u8; 0x100000],
            ax: 0,
            cx: 0,
            dx: 0,
            bx: 0,
            sp: STACK_TOP,
            bp: 0,
            si: 0,
            di: 0,
            es: crate::parser::DATA_SEG,
            cs: 0,
            ss: STACK_SEG,
            ds: crate::parser::DATA_SEG,
            cf: false,
            pf: false,
            af: false,
            zf: false,
            sf: false,
            tf: false,
            df: false,
            of: false,
            call_stack: Vec::new(),
            ip: 0,
            halted: false,
        };
        c.es = c.ds;
        c
    }

    // ---------- 寄存器读写 ----------
    fn get16(&self, r: Reg) -> u16 {
        match r {
            Reg::AX | Reg::AL | Reg::AH => self.ax,
            Reg::CX | Reg::CL | Reg::CH => self.cx,
            Reg::DX | Reg::DL | Reg::DH => self.dx,
            Reg::BX | Reg::BL | Reg::BH => self.bx,
            Reg::SP => self.sp,
            Reg::BP => self.bp,
            Reg::SI => self.si,
            Reg::DI => self.di,
            Reg::ES => self.es,
            Reg::CS => self.cs,
            Reg::SS => self.ss,
            Reg::DS => self.ds,
        }
    }

    fn set16(&mut self, r: Reg, v: u16) {
        match r {
            Reg::AX => self.ax = v,
            Reg::CX => self.cx = v,
            Reg::DX => self.dx = v,
            Reg::BX => self.bx = v,
            Reg::SP => self.sp = v,
            Reg::BP => self.bp = v,
            Reg::SI => self.si = v,
            Reg::DI => self.di = v,
            Reg::ES => self.es = v,
            Reg::CS => self.cs = v,
            Reg::SS => self.ss = v,
            Reg::DS => self.ds = v,
            _ => unreachable!("set16 on 8-bit reg"),
        }
    }

    fn get8(&self, r: Reg) -> u8 {
        let full = self.get16(r);
        match r {
            Reg::AL | Reg::CL | Reg::DL | Reg::BL => (full & 0xFF) as u8,
            Reg::AH | Reg::CH | Reg::DH | Reg::BH => ((full >> 8) & 0xFF) as u8,
            _ => unreachable!("get8 on 16-bit reg"),
        }
    }

    fn set8(&mut self, r: Reg, v: u8) {
        match r {
            Reg::AL => self.ax = (self.ax & 0xFF00) | v as u16,
            Reg::CL => self.cx = (self.cx & 0xFF00) | v as u16,
            Reg::DL => self.dx = (self.dx & 0xFF00) | v as u16,
            Reg::BL => self.bx = (self.bx & 0xFF00) | v as u16,
            Reg::AH => self.ax = (self.ax & 0x00FF) | ((v as u16) << 8),
            Reg::CH => self.cx = (self.cx & 0x00FF) | ((v as u16) << 8),
            Reg::DH => self.dx = (self.dx & 0x00FF) | ((v as u16) << 8),
            Reg::BH => self.bx = (self.bx & 0x00FF) | ((v as u16) << 8),
            _ => unreachable!("set8 on 16-bit reg"),
        }
    }

    fn get_reg(&self, r: Reg) -> u32 {
        if r.is_byte() {
            self.get8(r) as u32
        } else {
            self.get16(r) as u32
        }
    }

    fn set_reg(&mut self, r: Reg, v: u32) {
        if r.is_byte() {
            self.set8(r, (v & 0xFF) as u8);
        } else {
            self.set16(r, v as u16);
        }
    }

    // ---------- 内存 ----------
    fn ea(&self, op: &Operand) -> usize {
        if let Operand::Mem { seg, base, index, disp, .. } = op {
            let mut off: u32 = (*disp as u32) & 0xFFFF;
            if let Some(b) = base {
                off = off.wrapping_add(self.get16(*b) as u32);
            }
            if let Some(i) = index {
                off = off.wrapping_add(self.get16(*i) as u32);
            }
            off &= 0xFFFF;
            let seg_reg = seg.unwrap_or_else(|| match base {
                Some(Reg::BP) => Reg::SS,
                _ => Reg::DS,
            });
            let base_phys = (self.get16(seg_reg) as u32) << 4;
            ((base_phys + off) & 0xFFFFF) as usize
        } else {
            0
        }
    }

    fn mem_offset(&self, op: &Operand) -> u16 {
        if let Operand::Mem { base, index, disp, .. } = op {
            let mut off: u32 = (*disp as u32) & 0xFFFF;
            if let Some(b) = base {
                off = off.wrapping_add(self.get16(*b) as u32);
            }
            if let Some(i) = index {
                off = off.wrapping_add(self.get16(*i) as u32);
            }
            (off & 0xFFFF) as u16
        } else {
            0
        }
    }

    fn rd8(&self, addr: usize) -> u8 {
        self.mem[addr & 0xFFFFF]
    }
    fn rd16(&self, addr: usize) -> u16 {
        let a = addr & 0xFFFFF;
        (self.mem[a] as u16) | ((self.mem[(a + 1) & 0xFFFFF] as u16) << 8)
    }
    fn wr8(&mut self, addr: usize, v: u8) {
        self.mem[addr & 0xFFFFF] = v;
    }
    fn wr16(&mut self, addr: usize, v: u16) {
        let a = addr & 0xFFFFF;
        self.mem[a] = (v & 0xFF) as u8;
        self.mem[(a + 1) & 0xFFFFF] = (v >> 8) as u8;
    }

    // ---------- 操作数读写 ----------
    fn val(&self, op: &Operand, size: Size) -> Result<u32, RuntimeError> {
        Ok(match op {
            Operand::Imm(i) => (*i as u32) & mask(size),
            Operand::Reg(r) => self.get_reg(*r),
            Operand::Mem { .. } => {
                let a = self.ea(op);
                match size {
                    Size::Byte => self.rd8(a) as u32,
                    Size::Word | Size::Auto => self.rd16(a) as u32,
                    Size::Dword => {
                        let a = a & 0xFFFFF;
                        (self.mem[a] as u32)
                            | ((self.mem[(a + 1) & 0xFFFFF] as u32) << 8)
                            | ((self.mem[(a + 2) & 0xFFFFF] as u32) << 16)
                            | ((self.mem[(a + 3) & 0xFFFFF] as u32) << 24)
                    }
                }
            }
            Operand::Str(s) => {
                let b = s.as_bytes();
                if b.len() == 1 {
                    b[0] as u32
                } else {
                    return Err(RuntimeError {
                        msg: "string used as number.".to_string(),
                    });
                }
            }
            Operand::Irvine(_) => return Err(RuntimeError { msg: "invalid read.".to_string() }),
        })
    }

    fn put(&mut self, op: &Operand, size: Size, v: u32) -> Result<(), RuntimeError> {
        match op {
            Operand::Reg(r) => {
                self.set_reg(*r, v);
                Ok(())
            }
            Operand::Mem { .. } => {
                let a = self.ea(op);
                match size {
                    Size::Byte => self.wr8(a, (v & 0xFF) as u8),
                    Size::Word | Size::Auto => self.wr16(a, (v & 0xFFFF) as u16),
                    Size::Dword => {
                        self.wr8(a, (v & 0xFF) as u8);
                        self.wr8(a.wrapping_add(1), ((v >> 8) & 0xFF) as u8);
                        self.wr8(a.wrapping_add(2), ((v >> 16) & 0xFF) as u8);
                        self.wr8(a.wrapping_add(3), ((v >> 24) & 0xFF) as u8);
                    }
                }
                Ok(())
            }
            _ => Err(RuntimeError { msg: "cannot write to operand.".to_string() }),
        }
    }

    // 两操作数尺寸推断。
    fn infer_size(&self, a: &Operand, b: Option<&Operand>, line: usize) -> Result<Size, RuntimeError> {
        let sa = self.op_known_size(a);
        if let Some(s) = sa {
            return Ok(s);
        }
        if let Some(b) = b {
            if let Some(s) = self.op_known_size(b) {
                return Ok(s);
            }
        }
        Err(rt(line, "operand size is ambiguous; use byte/word ptr."))
    }

    fn op_known_size(&self, op: &Operand) -> Option<Size> {
        match op {
            Operand::Reg(r) => {
                if r.is_byte() {
                    Some(Size::Byte)
                } else {
                    Some(Size::Word)
                }
            }
            Operand::Mem { size, .. } => {
                if *size == Size::Auto {
                    None
                } else {
                    Some(*size)
                }
            }
            _ => None,
        }
    }

    // 计数操作数（移位/旋转）
    fn count_of(&self, op: &Operand) -> u32 {
        match op {
            Operand::Imm(i) => (*i as u32) & 0x1F,
            Operand::Reg(r) => self.get_reg(*r) & 0x1F,
            Operand::Mem { .. } => self.val(op, Size::Byte).unwrap_or(0) & 0x1F,
            _ => 0,
        }
    }

    // ---------- 标志位设置 ----------
    fn set_logic(&mut self, res: u32, size: Size) {
        let m = mask(size);
        let r = res & m;
        self.cf = false;
        self.of = false;
        self.af = false;
        self.zf = r == 0;
        self.sf = (r & (m ^ (m >> 1))) != 0;
        self.pf = parity8(r as u8);
    }

    fn set_add(&mut self, a: u32, b: u32, cin: u32, size: Size) -> u32 {
        let m = mask(size);
        let sign = m ^ (m >> 1);
        let am = a & m;
        let bm = b & m;
        let sum = am + bm + (cin & 1);
        let res = sum & m;
        self.cf = sum > m;
        self.zf = res == 0;
        self.sf = (res & sign) != 0;
        self.of = ((am ^ res) & (bm ^ res) & sign) != 0;
        self.af = ((am ^ bm ^ res) & 0x10) != 0;
        self.pf = parity8(res as u8);
        res
    }

    fn set_sub(&mut self, a: u32, b: u32, size: Size) -> u32 {
        let m = mask(size);
        let sign = m ^ (m >> 1);
        let am = a & m;
        let bm = b & m;
        let res = (am.wrapping_sub(bm)) & m;
        self.cf = am < bm;
        self.zf = res == 0;
        self.sf = (res & sign) != 0;
        self.of = ((am ^ bm) & (am ^ res) & sign) != 0;
        self.af = ((am ^ bm ^ res) & 0x10) != 0;
        self.pf = parity8(res as u8);
        res
    }

    // ---------- 栈 ----------
    fn push16(&mut self, v: u16, line: usize) -> Result<(), RuntimeError> {
        if self.sp <= 1 {
            return Err(rt(line, "stack overflow."));
        }
        self.sp = self.sp.wrapping_sub(2);
        let a = ((self.ss as u32) << 4).wrapping_add(self.sp as u32) as usize;
        self.wr16(a & 0xFFFFF, v);
        Ok(())
    }
    fn pop16(&mut self, _line: usize) -> Result<u16, RuntimeError> {
        let a = ((self.ss as u32) << 4).wrapping_add(self.sp as u32) as usize;
        let v = self.rd16(a & 0xFFFFF);
        self.sp = self.sp.wrapping_add(2);
        Ok(v)
    }

    fn flags_word(&self) -> u16 {
        let mut f: u16 = 0xF002; // bit1=1 reserved, bit15..12=1 reserved
        if self.cf {
            f |= 1;
        }
        if self.pf {
            f |= 4;
        }
        if self.af {
            f |= 0x10;
        }
        if self.zf {
            f |= 0x40;
        }
        if self.sf {
            f |= 0x80;
        }
        if self.tf {
            f |= 0x100;
        }
        if true {
            f |= 0x200; // IF always 1 in our model
        }
        if self.df {
            f |= 0x400;
        }
        if self.of {
            f |= 0x800;
        }
        f
    }
    fn set_flags_word(&mut self, f: u16) {
        self.cf = f & 1 != 0;
        self.pf = f & 4 != 0;
        self.af = f & 0x10 != 0;
        self.zf = f & 0x40 != 0;
        self.sf = f & 0x80 != 0;
        self.tf = f & 0x100 != 0;
        self.df = f & 0x400 != 0;
        self.of = f & 0x800 != 0;
    }

    // ---------- 加载 ----------
    pub fn load(&mut self, prog: &Program) {
        for d in &prog.data {
            let base = ((prog.data_seg as u32) << 4) + d.offset;
            for (i, b) in d.bytes.iter().enumerate() {
                self.mem[(base as usize + i) & 0xFFFFF] = *b;
            }
        }
        self.ds = prog.data_seg;
        self.es = prog.data_seg;
        self.ss = prog.stack_seg;
        self.sp = prog.stack_top;
        self.ip = prog.entry;
        self.halted = false;
    }

    pub fn reset(&mut self) {
        let fresh = Cpu::new();
        *self = fresh;
    }

    // ---------- 主运行循环 ----------
    pub fn run(&mut self, prog: &Program) -> Result<(), RuntimeError> {
        self.load(prog);
        let mut steps: u64 = 0;
        while self.ip < prog.stmts.len() && !self.halted {
            steps += 1;
            if steps > 50_000_000 {
                return Err(RuntimeError { msg: "  runtime error: step limit exceeded (infinite loop?).".to_string() });
            }
            let stmt = &prog.stmts[self.ip];
            match stmt {
                Stmt::Label(_) => self.ip += 1,
                Stmt::Instr { mnem, op1, op2, line } => {
                    let mnem = mnem.clone();
                    let op1 = op1.clone();
                    let op2 = op2.clone();
                    let line = *line;
                    self.ip = self.exec(&mnem, &op1, &op2, line, self.ip)?;
                }
            }
        }
        Ok(())
    }

    // REPL 单步：执行一条指令（在当前 cpu 上，ip 忽略）
    pub fn exec_one(&mut self, mnem: &str, op1: &Option<Operand>, op2: &Option<Operand>, line: usize) -> Result<(), RuntimeError> {
        let _ = self.exec(mnem, op1, op2, line, 0)?;
        Ok(())
    }

    fn exec(
        &mut self,
        mnem: &str,
        op1: &Option<Operand>,
        op2: &Option<Operand>,
        line: usize,
        ip: usize,
    ) -> Result<usize, RuntimeError> {
        macro_rules! o1 {
            () => {
                op1.as_ref().ok_or_else(|| rt(line, "missing operand 1."))?
            };
        }
        macro_rules! o2 {
            () => {
                op2.as_ref().ok_or_else(|| rt(line, "missing operand 2."))?
            };
        }

        match mnem {
            "nop" => Ok(ip + 1),
            "hlt" => {
                self.halted = true;
                Ok(ip + 1)
            }

            "mov" => {
                let dst = o1!();
                let src = o2!();
                let size = self.infer_size(dst, Some(src), line)?;
                let v = self.val(src, size)?;
                self.put(dst, size, v)?;
                Ok(ip + 1)
            }
            "xchg" => {
                let a = o1!();
                let b = o2!();
                let size = self.infer_size(a, Some(b), line)?;
                let va = self.val(a, size)?;
                let vb = self.val(b, size)?;
                self.put(a, size, vb)?;
                self.put(b, size, va)?;
                Ok(ip + 1)
            }
            "lea" => {
                let dst = o1!();
                let mem = o2!();
                let off = self.mem_offset(mem);
                self.put(dst, Size::Word, off as u32)?;
                Ok(ip + 1)
            }
            "push" => {
                let src = o1!();
                let v = self.val(src, Size::Word)?;
                self.push16((v & 0xFFFF) as u16, line)?;
                Ok(ip + 1)
            }
            "pop" => {
                let dst = o1!();
                let v = self.pop16(line)?;
                self.put(dst, Size::Word, v as u32)?;
                Ok(ip + 1)
            }
            "pushf" => {
                self.push16(self.flags_word(), line)?;
                Ok(ip + 1)
            }
            "popf" => {
                let v = self.pop16(line)?;
                self.set_flags_word(v);
                Ok(ip + 1)
            }
            "lahf" => {
                let mut ah: u8 = 2;
                if self.sf { ah |= 0x80; }
                if self.zf { ah |= 0x40; }
                if self.af { ah |= 0x10; }
                if self.pf { ah |= 4; }
                if self.cf { ah |= 1; }
                self.set8(Reg::AH, ah);
                Ok(ip + 1)
            }
            "sahf" => {
                let ah = self.get8(Reg::AH);
                self.sf = ah & 0x80 != 0;
                self.zf = ah & 0x40 != 0;
                self.af = ah & 0x10 != 0;
                self.pf = ah & 4 != 0;
                self.cf = ah & 1 != 0;
                Ok(ip + 1)
            }

            // 算术
            "add" | "adc" | "sub" | "sbb" | "cmp" => {
                let dst = o1!();
                let src = o2!();
                let size = self.infer_size(dst, Some(src), line)?;
                let a = self.val(dst, size)?;
                let b = self.val(src, size)?;
                let res = match mnem {
                    "add" => self.set_add(a, b, 0, size),
                    "adc" => self.set_add(a, b, self.cf as u32, size),
                    "sub" | "cmp" => self.set_sub(a, b, size),
                    "sbb" => self.set_sub(a, b.wrapping_add(self.cf as u32), size),
                    _ => unreachable!(),
                };
                if mnem != "cmp" {
                    self.put(dst, size, res)?;
                }
                Ok(ip + 1)
            }
            "inc" => {
                let dst = o1!();
                let size = self.infer_size(dst, None, line).or(Ok(Size::Word))?;
                let a = self.val(dst, size)?;
                let saved_cf = self.cf;
                let res = self.set_add(a, 1, 0, size);
                self.cf = saved_cf;
                self.put(dst, size, res)?;
                Ok(ip + 1)
            }
            "dec" => {
                let dst = o1!();
                let size = self.infer_size(dst, None, line).or(Ok(Size::Word))?;
                let a = self.val(dst, size)?;
                let saved_cf = self.cf;
                let res = self.set_sub(a, 1, size);
                self.cf = saved_cf;
                self.put(dst, size, res)?;
                Ok(ip + 1)
            }
            "neg" => {
                let dst = o1!();
                let size = self.infer_size(dst, None, line).or(Ok(Size::Word))?;
                let a = self.val(dst, size)?;
                let res = self.set_sub(0, a, size);
                self.cf = a != 0;
                self.put(dst, size, res)?;
                Ok(ip + 1)
            }

            "mul" => {
                let src = o1!();
                let size = self.op_known_size(src).ok_or_else(|| rt(line, "mul operand size unknown."))?;
                let b = self.val(src, size)?;
                match size {
                    Size::Byte => {
                        let al = self.get8(Reg::AL) as u32;
                        let res = al.wrapping_mul(b & 0xFF);
                        self.ax = (res & 0xFFFF) as u16;
                        let ah = (res >> 8) & 0xFF;
                        self.cf = ah != 0;
                        self.of = ah != 0;
                    }
                    _ => {
                        let ax = self.ax as u32;
                        let res = ax.wrapping_mul(b & 0xFFFF);
                        self.ax = (res & 0xFFFF) as u16;
                        self.dx = ((res >> 16) & 0xFFFF) as u16;
                        self.cf = self.dx != 0;
                        self.of = self.dx != 0;
                    }
                }
                Ok(ip + 1)
            }
            "imul" => {
                // 1/2 操作数形式
                match (op1, op2) {
                    (Some(_), None) => {
                        let src = o1!();
                        let size = self.op_known_size(src).ok_or_else(|| rt(line, "imul operand size unknown."))?;
                        let b = self.val(src, size)?;
                        match size {
                            Size::Byte => {
                                let al = self.get8(Reg::AL) as i8 as i32;
                                let sb = (b as u8) as i8 as i32;
                                let res = al.wrapping_mul(sb);
                                self.ax = (res as i16) as u16;
                                let exp = (res as i16) as i32;
                                self.cf = exp != res;
                                self.of = exp != res;
                            }
                            _ => {
                                let ax = self.ax as i16 as i32;
                                let sb = (b as u16) as i16 as i32;
                                let res = ax.wrapping_mul(sb);
                                self.ax = (res as i16) as u16;
                                self.dx = ((res >> 16) as u16) & 0xFFFF;
                                let exp = (res as i16) as i32;
                                self.cf = exp != res;
                                self.of = exp != res;
                            }
                        }
                    }
                    (Some(a), Some(b)) => {
                        // imul r, r/m   (186+ 扩展)
                        let size = self.op_known_size(a).unwrap_or(Size::Word);
                        let av = self.val(a, size)? as u32;
                        let bv = self.val(b, size)? as u32;
                        let m = mask(size);
                        let res_full = (av as i32).wrapping_mul(bv as i32);
                        let res = (res_full as u32) & m;
                        let ext = (res as i32) as i64;
                        self.cf = ext != res_full as i64;
                        self.of = ext != res_full as i64;
                        self.put(a, size, res)?;
                    }
                    _ => return Err(rt(line, "imul needs operand(s).")),
                }
                Ok(ip + 1)
            }
            "div" => {
                let src = o1!();
                let size = self.op_known_size(src).ok_or_else(|| rt(line, "div operand size unknown."))?;
                let b = self.val(src, size)?;
                if b & mask(size) == 0 {
                    return Err(rt(line, "divide by zero."));
                }
                match size {
                    Size::Byte => {
                        let ax = self.ax as u32;
                        let q = ax / (b & 0xFF);
                        let r = ax % (b & 0xFF);
                        if q > 0xFF {
                            return Err(rt(line, "divide overflow."));
                        }
                        self.set8(Reg::AL, q as u8);
                        self.set8(Reg::AH, r as u8);
                    }
                    _ => {
                        let dxax = ((self.dx as u32) << 16) | self.ax as u32;
                        let q = dxax / (b & 0xFFFF);
                        let r = dxax % (b & 0xFFFF);
                        if q > 0xFFFF {
                            return Err(rt(line, "divide overflow."));
                        }
                        self.ax = q as u16;
                        self.dx = r as u16;
                    }
                }
                Ok(ip + 1)
            }
            "idiv" => {
                let src = o1!();
                let size = self.op_known_size(src).ok_or_else(|| rt(line, "idiv operand size unknown."))?;
                let b = self.val(src, size)?;
                if b & mask(size) == 0 {
                    return Err(rt(line, "divide by zero."));
                }
                match size {
                    Size::Byte => {
                        let ax = self.ax as i16 as i32;
                        let divisor = (b as u8) as i8 as i32;
                        // 8086 idiv 向零截断
                        let q = ax / divisor;
                        let r = ax % divisor;
                        if q < -128 || q > 127 {
                            return Err(rt(line, "divide overflow."));
                        }
                        self.set8(Reg::AL, q as i8 as u8);
                        self.set8(Reg::AH, r as i8 as u8);
                    }
                    _ => {
                        let dxax = (((self.dx as u32) << 16) | self.ax as u32) as i32;
                        let divisor = (b as u16) as i16 as i32;
                        let q = dxax / divisor;
                        let r = dxax % divisor;
                        if q < -32768 || q > 32767 {
                            return Err(rt(line, "divide overflow."));
                        }
                        self.ax = q as i16 as u16;
                        self.dx = r as i16 as u16;
                    }
                }
                Ok(ip + 1)
            }
            "cbw" => {
                let al = self.get8(Reg::AL) as i8;
                self.ax = (al as i16) as u16;
                Ok(ip + 1)
            }
            "cwd" => {
                let ax = self.ax as i16;
                self.dx = if ax < 0 { 0xFFFF } else { 0 };
                Ok(ip + 1)
            }

            // 逻辑
            "and" | "or" | "xor" | "test" => {
                let dst = o1!();
                let src = o2!();
                let size = self.infer_size(dst, Some(src), line)?;
                let a = self.val(dst, size)?;
                let b = self.val(src, size)?;
                let res = match mnem {
                    "and" | "test" => a & b,
                    "or" => a | b,
                    "xor" => a ^ b,
                    _ => unreachable!(),
                };
                self.set_logic(res, size);
                if mnem != "test" {
                    self.put(dst, size, res)?;
                }
                Ok(ip + 1)
            }
            "not" => {
                let dst = o1!();
                let size = self.infer_size(dst, None, line).or(Ok(Size::Word))?;
                let a = self.val(dst, size)?;
                self.put(dst, size, (!a) & mask(size))?;
                Ok(ip + 1)
            }

            // 移位/旋转
            "shl" | "sal" | "shr" | "sar" | "rol" | "ror" | "rcl" | "rcr" => {
                let dst = o1!();
                let cnt = if let Some(c) = op2 { self.count_of(c) } else { 1 };
                let size = self.infer_size(dst, None, line).or(Ok(Size::Word))?;
                let val = self.val(dst, size)?;
                let res = self.do_shift(mnem, val, cnt, size);
                self.put(dst, size, res)?;
                Ok(ip + 1)
            }

            // 标志位
            "clc" => {
                self.cf = false;
                Ok(ip + 1)
            }
            "stc" => {
                self.cf = true;
                Ok(ip + 1)
            }
            "cmc" => {
                self.cf = !self.cf;
                Ok(ip + 1)
            }
            "cld" => {
                self.df = false;
                Ok(ip + 1)
            }
            "std" => {
                self.df = true;
                Ok(ip + 1)
            }
            "cli" => Ok(ip + 1),
            "sti" => Ok(ip + 1),

            // 跳转
            "jmp" => {
                let t = self.jump_target(o1!(), line)?;
                Ok(t)
            }
            "je" | "jz" => self.cond_jump(self.zf, o1!(), ip, line),
            "jne" | "jnz" => self.cond_jump(!self.zf, o1!(), ip, line),
            "jc" | "jb" | "jnae" => self.cond_jump(self.cf, o1!(), ip, line),
            "jnc" | "jnb" | "jae" => self.cond_jump(!self.cf, o1!(), ip, line),
            "jbe" | "jna" => self.cond_jump(self.cf || self.zf, o1!(), ip, line),
            "ja" | "jnbe" => self.cond_jump(!self.cf && !self.zf, o1!(), ip, line),
            "jl" | "jnge" => self.cond_jump(self.sf != self.of, o1!(), ip, line),
            "jge" | "jnl" => self.cond_jump(self.sf == self.of, o1!(), ip, line),
            "jle" | "jng" => self.cond_jump(self.zf || self.sf != self.of, o1!(), ip, line),
            "jg" | "jnle" => self.cond_jump(!self.zf && self.sf == self.of, o1!(), ip, line),
            "js" => self.cond_jump(self.sf, o1!(), ip, line),
            "jns" => self.cond_jump(!self.sf, o1!(), ip, line),
            "jo" => self.cond_jump(self.of, o1!(), ip, line),
            "jno" => self.cond_jump(!self.of, o1!(), ip, line),
            "jp" | "jpe" => self.cond_jump(self.pf, o1!(), ip, line),
            "jnp" | "jpo" => self.cond_jump(!self.pf, o1!(), ip, line),
            "jcxz" => self.cond_jump(self.cx == 0, o1!(), ip, line),

            "loop" => {
                let t = self.jump_target(o1!(), line)?;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 {
                    Ok(t)
                } else {
                    Ok(ip + 1)
                }
            }
            "loope" | "loopz" => {
                let t = self.jump_target(o1!(), line)?;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 && self.zf {
                    Ok(t)
                } else {
                    Ok(ip + 1)
                }
            }
            "loopne" | "loopnz" => {
                let t = self.jump_target(o1!(), line)?;
                self.cx = self.cx.wrapping_sub(1);
                if self.cx != 0 && !self.zf {
                    Ok(t)
                } else {
                    Ok(ip + 1)
                }
            }

            "call" => {
                let target = o1!();
                if let Operand::Irvine(name) = target {
                    self.call_irvine(name, line)?;
                    return Ok(ip + 1);
                }
                let t = self.jump_target(target, line)?;
                self.call_stack.push(ip + 1);
                Ok(t)
            }
            "ret" => {
                if let Some(ret_ip) = self.call_stack.pop() {
                    if let Some(Operand::Imm(n)) = op1 {
                        self.sp = self.sp.wrapping_add((*n as u16) * 2);
                    }
                    Ok(ret_ip)
                } else {
                    Err(rt(line, "ret with empty call stack."))
                }
            }

            "int" => {
                let n = self.val(o1!(), Size::Byte)? as u8;
                self.do_int(n, line)?;
                Ok(ip + 1)
            }

            _ => Err(rt(line, &format!("unknown instruction: \"{}\".", mnem))),
        }
    }

    fn cond_jump(&self, cond: bool, target: &Operand, ip: usize, line: usize) -> Result<usize, RuntimeError> {
        if cond {
            self.jump_target(target, line)
        } else {
            Ok(ip + 1)
        }
    }

    fn jump_target(&self, op: &Operand, line: usize) -> Result<usize, RuntimeError> {
        match op {
            Operand::Imm(i) => Ok(*i as usize),
            _ => Err(rt(line, "invalid jump target.")),
        }
    }

    fn do_shift(&mut self, kind: &str, val: u32, count: u32, size: Size) -> u32 {
        let m = mask(size);
        let bits = bits_of(size);
        let msb = 1u32 << (bits - 1);
        if count == 0 {
            return val & m;
        }
        let mut v = val & m;
        match kind {
            "shl" | "sal" => {
                let res = if count >= bits { 0 } else { (v << count) & m };
                let new_cf = if count <= bits {
                    (v >> (bits - count)) & 1
                } else {
                    0
                };
                self.cf = new_cf != 0;
                if count == 1 {
                    self.of = ((res ^ (if new_cf != 0 { msb } else { 0 })) & msb) != 0;
                }
                self.set_logic(res, size);
                res
            }
            "shr" => {
                let res = v >> count;
                let new_cf = (v >> (count - 1)) & 1;
                self.cf = new_cf != 0;
                if count == 1 {
                    self.of = (v & msb) != 0;
                }
                self.set_logic(res, size);
                res
            }
            "sar" => {
                let s = (v as i64) << (32 - bits);
                let shifted = (s >> count) as u32;
                let res = (shifted >> (32 - bits)) & m;
                let new_cf = (v >> (count - 1)) & 1;
                self.cf = new_cf != 0;
                if count == 1 {
                    self.of = false;
                }
                self.set_logic(res, size);
                res
            }
            "rol" => {
                let c = count % bits;
                if c == 0 {
                    return v;
                }
                let res = ((v << c) | (v >> (bits - c))) & m;
                self.cf = res & 1 != 0;
                if count == 1 {
                    self.of = ((res & msb) != 0) ^ ((res & 1) != 0);
                }
                self.set_logic(res, size);
                res
            }
            "ror" => {
                let c = count % bits;
                if c == 0 {
                    return v;
                }
                let res = ((v >> c) | (v << (bits - c))) & m;
                self.cf = res & msb != 0;
                if count == 1 {
                    let top2 = (res >> (bits - 1)) & 1;
                    let nxt = (res >> (bits - 2)) & 1;
                    self.of = top2 != nxt;
                }
                self.set_logic(res, size);
                res
            }
            "rcl" | "rcr" => {
                let mut cf = self.cf;
                for _ in 0..count {
                    match kind {
                        "rcl" => {
                            let new_cf = (v & msb) != 0;
                            v = ((v << 1) & m) | if cf { 1 } else { 0 };
                            cf = new_cf;
                        }
                        "rcr" => {
                            let new_cf = (v & 1) != 0;
                            v = (v >> 1) | if cf { msb } else { 0 };
                            cf = new_cf;
                        }
                        _ => {}
                    }
                }
                self.cf = cf;
                self.set_logic(v, size);
                v
            }
            _ => v,
        }
    }

    // ---------- DOS 中断 ----------
    fn do_int(&mut self, n: u8, line: usize) -> Result<(), RuntimeError> {
        match n {
            0x20 => {
                self.halted = true;
                Ok(())
            }
            0x21 => {
                let ah = self.get8(Reg::AH);
                match ah {
                    0x01 => {
                        // 读字符并回显 → AL
                        let c = read_char(true);
                        self.set8(Reg::AL, c);
                        Ok(())
                    }
                    0x02 => {
                        // 输出 DL
                        let c = self.get8(Reg::DL);
                        print_char(c);
                        Ok(())
                    }
                    0x06 => {
                        let dl = self.get8(Reg::DL);
                        if dl == 0xFF {
                            // 无输入检测（非阻塞），简化：返回 ZF=1 无字符
                            self.zf = true;
                        } else {
                            print_char(dl);
                        }
                        Ok(())
                    }
                    0x07 | 0x08 => {
                        let c = read_char(false);
                        self.set8(Reg::AL, c);
                        Ok(())
                    }
                    0x09 => {
                        // 输出 DS:DX 处以 '$' 结束的字符串
                        let off = self.dx as u32;
                        let base = ((self.ds as u32) << 4) + off;
                        let mut a = base as usize;
                        let mut bytes = Vec::new();
                        loop {
                            let ch = self.mem[a & 0xFFFFF];
                            if ch == b'$' {
                                break;
                            }
                            bytes.push(ch);
                            a = a.wrapping_add(1);
                        }
                        print!("{}", String::from_utf8_lossy(&bytes));
                        let _ = std::io::stdout().flush();
                        Ok(())
                    }
                    0x0A => {
                        // 缓冲输入 DS:DX
                        let off = self.dx as u32;
                        let base = (((self.ds as u32) << 4) + off) as usize;
                        let max = self.mem[base & 0xFFFFF] as usize;
                        let mut input = String::new();
                        let _ = std::io::stdin().read_line(&mut input);
                        let input = input.trim_end_matches(['\r', '\n']).to_string();
                        let n = input.len().min(max);
                        self.mem[(base + 1) & 0xFFFFF] = n as u8;
                        for (i, b) in input.bytes().take(n).enumerate() {
                            self.mem[(base + 2 + i) & 0xFFFFF] = b;
                        }
                        Ok(())
                    }
                    0x0B => {
                        self.set8(Reg::AL, 0);
                        Ok(())
                    }
                    0x4C => {
                        self.halted = true;
                        Ok(())
                    }
                    _ => Err(rt(line, &format!("unsupported int 21h function {:02X}h.", ah))),
                }
            }
            _ => Err(rt(line, &format!("unsupported int {}h.", n))),
        }
    }

    // ---------- Irvine 例程 ----------
    fn call_irvine(&mut self, name: &str, line: usize) -> Result<(), RuntimeError> {
        match name {
            "readint" => {
                let v = read_signed();
                self.ax = (v as i16) as u16;
                Ok(())
            }
            "readdec" => {
                let v = read_signed().max(0);
                self.ax = v as u16;
                Ok(())
            }
            "readhex" => {
                let v = read_hex();
                self.ax = v;
                Ok(())
            }
            "readchar" => {
                let c = read_char(false);
                self.set8(Reg::AL, c);
                Ok(())
            }
            "readstring" => {
                // DS:DX = buffer, CX = max count → 读入并 null 结束，AX = 实际字符数
                let off = self.dx as u32;
                let base = (((self.ds as u32) << 4) + off) as usize;
                let max = self.cx as usize;
                let mut input = String::new();
                let _ = std::io::stdin().read_line(&mut input);
                let input = input.trim_end_matches(['\r', '\n']).to_string();
                let n = input.len().min(if max > 0 { max - 1 } else { 0 });
                for (i, b) in input.bytes().take(n).enumerate() {
                    self.mem[(base + i) & 0xFFFFF] = b;
                }
                if max > 0 {
                    self.mem[(base + n) & 0xFFFFF] = 0;
                }
                self.ax = n as u16;
                Ok(())
            }
            "writeint" => {
                let v = self.ax as i16;
                print!("{}", v);
                let _ = std::io::stdout().flush();
                Ok(())
            }
            "writedec" => {
                print!("{}", self.ax);
                let _ = std::io::stdout().flush();
                Ok(())
            }
            "writehex" => {
                print!("{:04X}h", self.ax);
                let _ = std::io::stdout().flush();
                Ok(())
            }
            "writechar" => {
                print_char(self.get8(Reg::AL));
                Ok(())
            }
            "writestring" => {
                // DS:DX 处以 0 或 '$' 结束的字符串
                let off = self.dx as u32;
                let base = (((self.ds as u32) << 4) + off) as usize;
                let mut a = base;
                let mut bytes = Vec::new();
                loop {
                    let ch = self.mem[a & 0xFFFFF];
                    if ch == 0 || ch == b'$' {
                        break;
                    }
                    bytes.push(ch);
                    a = a.wrapping_add(1);
                }
                print!("{}", String::from_utf8_lossy(&bytes));
                let _ = std::io::stdout().flush();
                Ok(())
            }
            "crlf" => {
                println!();
                Ok(())
            }
            "clrscr" => {
                print!("\x1b[2J\x1b[H");
                let _ = std::io::stdout().flush();
                Ok(())
            }
            "dumpregs" => {
                self.print_registers();
                Ok(())
            }
            "waitmsg" => {
                print!("Press [Enter] to continue . . . ");
                let _ = std::io::stdout().flush();
                let mut s = String::new();
                let _ = std::io::stdin().read_line(&mut s);
                Ok(())
            }
            "stringlength" => {
                let off = self.dx as u32;
                let base = (((self.ds as u32) << 4) + off) as usize;
                let mut a = base;
                let mut n: u16 = 0;
                while self.mem[a & 0xFFFFF] != 0 {
                    n += 1;
                    a = a.wrapping_add(1);
                }
                self.ax = n;
                Ok(())
            }
            _ => {
                if contains_ic(IRVINE, name) {
                    Err(rt(line, &format!("Irvine routine not implemented: \"{}\".", name)))
                } else {
                    Err(rt(line, &format!("unknown call target: \"{}\".", name)))
                }
            }
        }
    }

    // ---------- 调试输出 ----------
    pub fn print_registers(&self) {
        println!("  AX={:04X}  BX={:04X}  CX={:04X}  DX={:04X}", self.ax, self.bx, self.cx, self.dx);
        println!("  SI={:04X}  DI={:04X}  BP={:04X}  SP={:04X}", self.si, self.di, self.bp, self.sp);
        println!("  DS={:04X}  ES={:04X}  SS={:04X}  CS={:04X}", self.ds, self.es, self.ss, self.cs);
        println!(
            "  FLAGS:  CF={}  PF={}  AF={}  ZF={}  SF={}  OF={}  DF={}",
            self.cf as u8, self.pf as u8, self.af as u8, self.zf as u8, self.sf as u8, self.of as u8, self.df as u8
        );
        println!();
    }
}

// ---------- 输入输出辅助 ----------
fn contains_ic(list: &[&str], s: &str) -> bool {
    list.iter().any(|x| x.eq_ignore_ascii_case(s))
}

fn print_char(c: u8) {
    print!("{}", c as char);
    let _ = std::io::stdout().flush();
}

fn read_char(echo: bool) -> u8 {
    let mut s = String::new();
    if std::io::stdin().read_line(&mut s).is_ok() {
        let s = s.trim_end_matches(['\r', '\n']);
        if let Some(b) = s.bytes().next() {
            if echo {
                print_char(b);
            }
            b
        } else {
            0
        }
    } else {
        0
    }
}

fn read_signed() -> i64 {
    loop {
        let mut s = String::new();
        if std::io::stdin().read_line(&mut s).is_err() {
            return 0;
        }
        let s = s.trim();
        match s.parse::<i64>() {
            Ok(v) => return v,
            Err(_) => {
                println!("  invalid integer, please reinput:");
            }
        }
    }
}

fn read_hex() -> u16 {
    loop {
        let mut s = String::new();
        if std::io::stdin().read_line(&mut s).is_err() {
            return 0;
        }
        let s = s.trim().trim_end_matches(['h', 'H']);
        match u32::from_str_radix(s, 16) {
            Ok(v) => return v as u16,
            Err(_) => {
                println!("  invalid hex, please reinput:");
            }
        }
    }
}
