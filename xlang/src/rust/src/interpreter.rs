// 解释执行器：寄存器、内存、栈，以及全部指令的执行。

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::sentence::{Sentence, SentenceType};
use crate::token::{Token, TokenType};

// 寄存器数值类型：寄存器可以存整数 / 浮点 / 字符串。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Long(i64),
    Double(f64),
    Str(String),
}

impl Value {
    /// 输出用的字符串表示。
    pub fn to_display(&self) -> String {
        match self {
            Value::Long(v) => v.to_string(),
            Value::Double(v) => {
                // 整数 double 直接显示为整数
                let s = format!("{}", v);
                s
            }
            Value::Str(s) => s.clone(),
        }
    }

    /// 类型名，用于 PrintRegisters。
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Long(_) => "Int64",
            Value::Double(_) => "Double",
            Value::Str(_) => "String",
        }
    }

    /// 是否为字符串
    pub fn is_str(&self) -> bool {
        matches!(self, Value::Str(_))
    }

    /// 是否为浮点
    pub fn is_double(&self) -> bool {
        matches!(self, Value::Double(_))
    }

    /// 是否为整数
    pub fn is_long(&self) -> bool {
        matches!(self, Value::Long(_))
    }
}

// 解释器状态。
pub struct Interpreter {
    /// 数据区，0x0000 - 0xFFFF
    memory: Vec<Option<Value>>,
    /// 栈，1024 个单元
    stack: Vec<Option<Value>>,

    ax: Value,
    bx: Value,
    cx: Value,
    dx: Value,

    sp: i64,
    ds: i64,
    flag: i64,
}

// 运行时错误
pub struct RuntimeError {
    pub msg: String,
}

impl Interpreter {
    pub fn new() -> Interpreter {
        let interp = Interpreter {
            memory: vec![None; 0xFFFF],
            stack: vec![None; 1024],
            ax: Value::Str("".to_string()),
            bx: Value::Str("".to_string()),
            cx: Value::Str("".to_string()),
            dx: Value::Str("".to_string()),
            sp: -1,
            ds: 0,
            flag: 0,
        };
        interp
    }
    /// 重置寄存器（ax/bx/cx/dx 置空字符串，sp=-1, ds=0, flag=0）。
    /// 注意：内存和栈不重置。
    pub fn reset_registers(&mut self) {
        self.ax = Value::Str(String::new());
        self.bx = Value::Str(String::new());
        self.cx = Value::Str(String::new());
        self.dx = Value::Str(String::new());
        self.sp = -1;
        self.ds = 0;
        self.flag = 0;
    }

    fn get_register(&self, name: &str) -> Option<&Value> {
        match name {
            "ax" => Some(&self.ax),
            "bx" => Some(&self.bx),
            "cx" => Some(&self.cx),
            "dx" => Some(&self.dx),
            _ => None,
        }
    }

    fn get_register_mut(&mut self, name: &str) -> Option<&mut Value> {
        match name {
            "ax" => Some(&mut self.ax),
            "bx" => Some(&mut self.bx),
            "cx" => Some(&mut self.cx),
            "dx" => Some(&mut self.dx),
            _ => None,
        }
    }

    /// 计算地址 = ds + 操作数（寄存器地址或数值地址）
    fn compute_address(&self, token: &Token) -> Result<usize, RuntimeError> {
        let mut address = self.ds;
        if token.type_ == TokenType::RegisterAddress {
            let reg = token.name.clone();
            // 寄存器地址取值
            match reg.as_str() {
                "ax" => address += match &self.ax {
                    Value::Long(v) => *v,
                    Value::Double(v) => *v as i64,
                    Value::Str(s) => s.parse::<i64>().unwrap_or(0),
                },
                "bx" => address += match &self.bx {
                    Value::Long(v) => *v,
                    Value::Double(v) => *v as i64,
                    Value::Str(s) => s.parse::<i64>().unwrap_or(0),
                },
                "cx" => address += match &self.cx {
                    Value::Long(v) => *v,
                    Value::Double(v) => *v as i64,
                    Value::Str(s) => s.parse::<i64>().unwrap_or(0),
                },
                "dx" => address += match &self.dx {
                    Value::Long(v) => *v,
                    Value::Double(v) => *v as i64,
                    Value::Str(s) => s.parse::<i64>().unwrap_or(0),
                },
                "sp" => address += self.sp,
                "ds" => address += self.ds,
                "flag" => address += self.flag,
                _ => {}
            }
        } else {
            address += token.name.parse::<i64>().unwrap_or(0);
        }

        if address < 0 || address >= 0xFFFF {
            return Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. memeory overflow at 0x{:x}.",
                    token.row, token.col, address
                ),
            });
        }

        Ok(address as usize)
    }

    /// 读取一个操作数的值。
    fn get_value(&self, token: &Token) -> Result<Value, RuntimeError> {
        match token.type_ {
            TokenType::Long => {
                let v = token
                    .name
                    .parse::<i64>()
                    .map_err(|_| RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. invalid long: \"{}\".",
                            token.row, token.col, token.name
                        ),
                    })?;
                Ok(Value::Long(v))
            }
            TokenType::Double => {
                let v = token.name.parse::<f64>().map_err(|_| RuntimeError {
                    msg: format!(
                        "  runtime error at: {} row {} col. invalid double: \"{}\".",
                        token.row, token.col, token.name
                    ),
                })?;
                Ok(Value::Double(v))
            }
            TokenType::String => Ok(Value::Str(token.name.clone())),
            TokenType::RegisterAddress | TokenType::NumericalAddress => {
                let addr = self.compute_address(token)?;
                Ok(self.memory[addr].clone().unwrap_or(Value::Str(String::new())))
            }
            TokenType::Register => {
                let name = token.name.clone();
                match name.as_str() {
                    "sp" => Ok(Value::Long(self.sp)),
                    "ds" => Ok(Value::Long(self.ds)),
                    "flag" => Ok(Value::Long(self.flag)),
                    "ax" | "bx" | "cx" | "dx" => Ok(self.get_register(&name).unwrap().clone()),
                    _ => Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. {} isn't a data unit.",
                            token.row, token.col, token.name
                        ),
                    }),
                }
            }
            _ => Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. {} isn't a data unit.",
                    token.row, token.col, token.name
                ),
            }),
        }
    }

    /// 写入一个操作数。
    fn set_value(&mut self, token: &Token, value: Value) -> Result<(), RuntimeError> {
        match token.type_ {
            TokenType::RegisterAddress | TokenType::NumericalAddress => {
                let addr = self.compute_address(token)?;
                self.memory[addr] = Some(value);
                Ok(())
            }
            TokenType::Register => {
                let name = token.name.clone();
                match name.as_str() {
                    "ax" | "bx" | "cx" | "dx" => {
                        let slot = self.get_register_mut(&name).unwrap();
                        *slot = value;
                        Ok(())
                    }
                    "sp" | "flag" => Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. {} is readonly.",
                            token.row, token.col, token.name
                        ),
                    }),
                    "ds" => {
                        if !value.is_long() {
                            return Err(RuntimeError {
                                msg: format!(
                                    "  runtime error at: {} row {} col. {} must be long type.",
                                    token.row, token.col, token.name
                                ),
                            });
                        }
                        if let Value::Long(v) = value {
                            self.ds = v;
                        }
                        Ok(())
                    }
                    _ => Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. {} isn't a data unit.",
                            token.row, token.col, token.name
                        ),
                    }),
                }
            }
            _ => Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. {} isn't a data unit.",
                    token.row, token.col, token.name
                ),
            }),
        }
    }

    /// 计算算术指令的结果。
    fn calculate(
        &self,
        instruct: &str,
        opt1: &Token,
        opt2: &Token,
    ) -> Result<Value, RuntimeError> {
        let value1 = self.get_value(opt1)?;
        let value2 = self.get_value(opt2)?;

        match instruct {
            "add" => {
                if value1.is_str() || value2.is_str() {
                    Ok(Value::Str(
                        value1.to_display() + &value2.to_display(),
                    ))
                } else if value1.is_double() || value2.is_double() {
                    let v1 = to_f64(&value1);
                    let v2 = to_f64(&value2);
                    Ok(Value::Double(v1 + v2))
                } else {
                    let v1 = to_i64(&value1);
                    let v2 = to_i64(&value2);
                    Ok(Value::Long(v1 + v2))
                }
            }
            "sub" => {
                if (!value1.is_str() && value2.is_str()) || (value1.is_str() && value2.is_double()) {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. invalid data type.",
                            opt2.row, opt2.col
                        ),
                    })
                } else if value1.is_str() {
                    let s1 = value1.to_display();
                    if value2.is_long() {
                        let len = s1.len() as i64 - to_i64(&value2);
                        if len <= 0 {
                            Ok(Value::Str(String::new()))
                        } else if len as usize > s1.len() {
                            Ok(Value::Str(s1))
                        } else {
                            Ok(Value::Str(s1[..len as usize].to_string()))
                        }
                    } else {
                        // value2 是字符串：过滤掉末尾子串
                        let s2 = value2.to_display();
                        if s1.ends_with(&s2) {
                            Ok(Value::Str(s1[..s1.len() - s2.len()].to_string()))
                        } else {
                            Ok(Value::Str(s1))
                        }
                    }
                } else if value1.is_double() || value2.is_double() {
                    let v1 = to_f64(&value1);
                    let v2 = to_f64(&value2);
                    Ok(Value::Double(v1 - v2))
                } else {
                    let v1 = to_i64(&value1);
                    let v2 = to_i64(&value2);
                    Ok(Value::Long(v1 - v2))
                }
            }
            "mul" => {
                if (value1.is_str() && !value2.is_long()) || value2.is_str() {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. invalid data type.",
                            opt2.row, opt2.col
                        ),
                    })
                } else if value1.is_str() {
                    let s1 = value1.to_display();
                    let times = to_i64(&value2);
                    let mut out = String::new();
                    for _ in 0..times {
                        out.push_str(&s1);
                    }
                    Ok(Value::Str(out))
                } else if value1.is_double() || value2.is_double() {
                    let v1 = to_f64(&value1);
                    let v2 = to_f64(&value2);
                    Ok(Value::Double(v1 * v2))
                } else {
                    let v1 = to_i64(&value1);
                    let v2 = to_i64(&value2);
                    Ok(Value::Long(v1 * v2))
                }
            }
            "div" => {
                let v1 = to_f64(&value1);
                let v2 = to_f64(&value2);
                if v2 == 0.0 {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. div zero.",
                            opt2.row, opt2.col
                        ),
                    })
                } else {
                    Ok(Value::Double(v1 / v2))
                }
            }
            "idv" => {
                let v1 = to_f64(&value1);
                let v2 = to_f64(&value2);
                if v2 == 0.0 {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. idv zero.",
                            opt2.row, opt2.col
                        ),
                    })
                } else {
                    let result = (v1 / v2).floor();
                    Ok(Value::Long(result as i64))
                }
            }
            "mod" => {
                if !value1.is_long() {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. invalid data type.",
                            opt1.row, opt1.col
                        ),
                    })
                } else if !value2.is_long() {
                    Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. invalid data type.",
                            opt2.row, opt2.col
                        ),
                    })
                } else {
                    let v2 = to_i64(&value2);
                    if v2 == 0 {
                        Err(RuntimeError {
                            msg: format!(
                                "  runtime error at: {} row {} col. mod zero.",
                                opt2.row, opt2.col
                            ),
                        })
                    } else {
                        Ok(Value::Long(to_i64(&value1) % v2))
                    }
                }
            }
            _ => Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. unknown instruction: \"{}\".",
                    opt1.row, opt1.col, instruct
                ),
            }),
        }
    }

    /// 执行一条语句，返回下一条语句的下标（供循环跳转使用）。
    pub fn run_one(&mut self, sentence: &Sentence, i: usize) -> Result<usize, RuntimeError> {
        if sentence.type_ == SentenceType::Label {
            return Ok(i + 1); // 调用方负责跳过
        }

        let name = sentence.instruct.name.clone();
        let opt1 = sentence.opt1.clone();
        let opt2 = sentence.opt2.clone();

        match name.as_str() {
            "mov" => {
                let value = self.get_value(opt2.as_ref().unwrap())?;
                self.set_value(opt1.as_ref().unwrap(), value)?;
                Ok(i + 1)
            }
            "add" | "sub" | "mul" | "div" | "idv" | "mod" => {
                let value = self.calculate(&name, opt1.as_ref().unwrap(), opt2.as_ref().unwrap())?;
                self.set_value(opt1.as_ref().unwrap(), value)?;
                Ok(i + 1)
            }
            "inc" => {
                let v1 = self.get_value(opt1.as_ref().unwrap())?;
                let value = match v1 {
                    Value::Long(v) => Value::Long(v + 1),
                    Value::Double(v) => Value::Double(v + 1.0),
                    Value::Str(s) => Value::Str(s + "1"),
                };
                self.set_value(opt1.as_ref().unwrap(), value)?;
                Ok(i + 1)
            }
            "dec" => {
                let v1 = self.get_value(opt1.as_ref().unwrap())?;
                let value = match v1 {
                    Value::Long(v) => Value::Long(v - 1),
                    Value::Double(v) => Value::Double(v - 1.0),
                    Value::Str(s) => {
                        let len = s.len() as i64 - 1;
                        if len <= 0 {
                            Value::Str(String::new())
                        } else {
                            Value::Str(s[..len as usize].to_string())
                        }
                    }
                };
                self.set_value(opt1.as_ref().unwrap(), value)?;
                Ok(i + 1)
            }
            "push" => {
                let value = self.get_value(opt1.as_ref().unwrap())?;
                if self.sp >= 1023 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack overflow at 0x{:x}.",
                            sentence.instruct.row, sentence.instruct.col, self.sp
                        ),
                    });
                }
                self.sp += 1;
                self.stack[self.sp as usize] = Some(value);
                Ok(i + 1)
            }
            "pop" => {
                if self.sp < 0 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack is empty at 0x{:x}.",
                            sentence.instruct.row, sentence.instruct.col, self.sp
                        ),
                    });
                }
                let value = self.stack[self.sp as usize].clone();
                self.sp -= 1;
                if let Some(opt) = &opt1 {
                    self.set_value(opt, value.unwrap_or(Value::Str(String::new())))?;
                }
                Ok(i + 1)
            }
            "jmp" => {
                let target = opt1.as_ref().unwrap().name.parse::<usize>().unwrap_or(0);
                Ok(target + 1)
            }
            "jnc" => {
                let target = opt1.as_ref().unwrap().name.parse::<usize>().unwrap_or(0);
                let cx_is_nonzero = match &self.cx {
                    Value::Str(s) => !s.is_empty(),
                    Value::Double(v) => *v != 0.0,
                    Value::Long(v) => *v != 0,
                };
                if cx_is_nonzero {
                    Ok(target + 1)
                } else {
                    Ok(i + 1)
                }
            }
            "cmp" => {
                let v1 = self.get_value(opt1.as_ref().unwrap())?;
                let v2 = self.get_value(opt2.as_ref().unwrap())?;
                if v1.type_name() != v2.type_name()
                    && (v1.is_str() || v2.is_str())
                {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. {} type not matching.",
                            opt2.as_ref().unwrap().row,
                            opt2.as_ref().unwrap().col,
                            opt2.as_ref().unwrap().name
                        ),
                    });
                }

                let result: f64 = if v1.is_str() {
                    // 忽略大小写比较
                    let s1 = v1.to_display().to_lowercase();
                    let s2 = v2.to_display().to_lowercase();
                    s1.cmp(&s2).to_order()
                } else {
                    to_f64(&v1) - to_f64(&v2)
                };

                self.flag = if result > 0.0 {
                    1
                } else if result < 0.0 {
                    -1
                } else {
                    0
                };
                Ok(i + 1)
            }
            "int" => {
                self.run_int(opt1.as_ref().unwrap())?;
                Ok(i + 1)
            }
            _ => Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. unknown instruction: \"{}\".",
                    sentence.instruct.row, sentence.instruct.col, name
                ),
            }),
        }
    }

    fn run_int(&mut self, opt1: &Token) -> Result<(), RuntimeError> {
        let n = opt1.name.parse::<i32>().unwrap_or(0);
        match n {
            1 => {
                if self.sp >= 1023 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack overflow at 0x{:x}.",
                            opt1.row, opt1.col, self.sp
                        ),
                    });
                }
                let mut input = String::new();
                let _ = std::io::stdin().read_line(&mut input);
                let input = input.trim_end_matches(['\r', '\n']).to_string();
                self.sp += 1;
                self.stack[self.sp as usize] = Some(Value::Str(input));
                Ok(())
            }
            2 => {
                if self.sp >= 1023 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack overflow at 0x{:x}.",
                            opt1.row, opt1.col, self.sp
                        ),
                    });
                }
                loop {
                    print!("  ");
                    let _ = std::io::stdout().flush();
                    let mut input = String::new();
                    let _ = std::io::stdin().read_line(&mut input);
                    let input = input.trim_end_matches(['\r', '\n']).to_string();

                    if let Ok(v) = input.parse::<i64>() {
                        self.sp += 1;
                        self.stack[self.sp as usize] = Some(Value::Long(v));
                        break;
                    } else if let Ok(v) = input.parse::<f64>() {
                        self.sp += 1;
                        self.stack[self.sp as usize] = Some(Value::Double(v));
                        break;
                    } else {
                        println!("  invalid input, please reinput: ");
                    }
                }
                Ok(())
            }
            3 => {
                if self.sp >= 1023 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack overflow at 0x{:x}.",
                            opt1.row, opt1.col, self.sp
                        ),
                    });
                }
                // Unix 微秒
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default();
                let us = now.as_micros() as i64;
                self.sp += 1;
                self.stack[self.sp as usize] = Some(Value::Long(us));
                Ok(())
            }
            10 => {
                if self.sp < 0 {
                    return Err(RuntimeError {
                        msg: format!(
                            "  runtime error at: {} row {} col. stack is empty at 0x{:x}.",
                            opt1.row, opt1.col, self.sp
                        ),
                    });
                }
                let value = self.stack[self.sp as usize].clone();
                self.sp -= 1;
                print!("{}", value.unwrap_or(Value::Str(String::new())).to_display());
                let _ = std::io::stdout().flush();
                Ok(())
            }
            11 => {
                println!();
                Ok(())
            }
            _ => Err(RuntimeError {
                msg: format!(
                    "  runtime error at: {} row {} col. unknow int number {}.",
                    opt1.row, opt1.col, opt1.name
                ),
            }),
        }
    }

    /// 运行整个语句列表。
    pub fn run(&mut self, sentences: &[Sentence]) -> Result<(), RuntimeError> {
        let mut i = 0usize;
        while i < sentences.len() {
            let sentence = &sentences[i];
            if sentence.type_ == SentenceType::Label {
                i += 1;
                continue;
            }
            i = self.run_one(sentence, i)?;
        }
        Ok(())
    }

    /// 打印所有寄存器状态。
    pub fn print_registers(&self) {
        println!("  all registers:\n");
        println!(
            "  AX:   [{}] \t{}",
            self.ax.type_name(),
            self.ax.to_display()
        );
        println!(
            "  BX:   [{}] \t{}",
            self.bx.type_name(),
            self.bx.to_display()
        );
        println!(
            "  CX:   [{}] \t{}",
            self.cx.type_name(),
            self.cx.to_display()
        );
        println!(
            "  DX:   [{}] \t{}",
            self.dx.type_name(),
            self.dx.to_display()
        );
        println!("  SP:   [Int64] \t{}", self.sp);
        println!("  DS:   [Int64] \t{}", self.ds);
        println!("  FLAG: [Int64] \t{}", self.flag);
        println!();
    }
}

fn to_f64(v: &Value) -> f64 {
    match v {
        Value::Long(x) => *x as f64,
        Value::Double(x) => *x,
        Value::Str(s) => s.parse::<f64>().unwrap_or(0.0),
    }
}

fn to_i64(v: &Value) -> i64 {
    match v {
        Value::Long(x) => *x,
        Value::Double(x) => *x as i64,
        Value::Str(s) => s.parse::<i64>().unwrap_or(0),
    }
}

// 用于字符串比较的排序值（-1/0/1）。
trait ToOrder {
    fn to_order(self) -> f64;
}

impl ToOrder for std::cmp::Ordering {
    fn to_order(self) -> f64 {
        match self {
            std::cmp::Ordering::Less => -1.0,
            std::cmp::Ordering::Equal => 0.0,
            std::cmp::Ordering::Greater => 1.0,
        }
    }
}
