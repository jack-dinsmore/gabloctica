mod memory;
use std::borrow::Cow;

use crate::{Command, bytecode::{GlobalFunction, VariableType}, machine::memory::Memory};

#[derive(Clone)]
pub struct Instructions {
    instructions: Cow<'static, [u8]>,
}
impl Instructions {
    pub fn from_compiled(instructions: &[u8]) -> Self {
        let instructions = Cow::Owned(instructions.to_vec());
        // Process the script
        Self {
            instructions,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum MachineError {
    Stack,
    Memory,
    Ip,
    Func,
    OpCode,
    Narg,
}

#[derive(Clone)]
pub struct Machine {
    pub stack: Vec<f64>,
    memory: Memory,
    pub ip: usize,
    instructions: Instructions,
    max_lines_per_tick: usize
}

#[derive(Debug)]
pub enum FunctionReturn<'a> {
    List(&'a mut Vec<f64>),
    Float(&'a mut f64),
    None
}
impl<'a> FunctionReturn<'a> {
    pub fn as_float(self) -> &'a mut f64 {
        match self {
            Self::Float(f) => f,
            _ => unreachable!()
        }
    }
    pub fn as_vec(self) -> &'a mut Vec<f64> {
        match self {
            Self::List(v) => v,
            _ => unreachable!()
        }
    }
}
#[derive(Debug)]
pub struct FunctionCall<'a> {
    pub func: GlobalFunction,
    pub args: Vec<f64>,
    pub return_val: FunctionReturn<'a>,
}

impl Machine {
    pub fn new(instructions: Instructions, max_lines_per_tick: usize) -> Self {
        let mut memory = Memory::new();
        let stack = vec![
            memory.allocate() as f64 // Empty argument list
        ];
        Self {
            stack,
            ip: 0,
            memory,
            instructions,
            max_lines_per_tick,
        }
    }

    /// Run until a call is encountered, or tick. Run the function call, arguments, and return variable
    pub fn run_to_call<'a> (&'a mut self) -> Result<Option<FunctionCall<'a>>, MachineError>{
        for _ in 0..self.max_lines_per_tick {
            if self.ip > self.instructions.instructions.len() {
                return Err(MachineError::Ip)
            }
            if self.ip >= self.instructions.instructions.len() {
                return Err(MachineError::Ip);
            }
            let command = match Command::try_from(self.instructions.instructions[self.ip]) {
                Ok(c) => c,
                _ => return Err(MachineError::OpCode)
            };
            match command {
                Command::Nop => (),
                Command::Push => {
                    self.stack.push(f64::from_le_bytes([
                        self.instructions.instructions[self.ip+1],
                        self.instructions.instructions[self.ip+2],
                        self.instructions.instructions[self.ip+3],
                        self.instructions.instructions[self.ip+4],
                        self.instructions.instructions[self.ip+5],
                        self.instructions.instructions[self.ip+6],
                        self.instructions.instructions[self.ip+7],
                        self.instructions.instructions[self.ip+8]
                    ]));
                    self.ip += 8;
                },
                Command::Pop => { self.stack.pop().ok_or(MachineError::Stack)?; },
                Command::Dup => { self.stack.push(*self.stack.last().ok_or(MachineError::Stack)?); }
                Command::Pip => { self.stack.push(self.ip as f64); },
                Command::Jpop => {
                    self.ip = self.stack.pop().ok_or(MachineError::Stack)?.round() as usize;
                    continue;
                },
                Command::Jmp => {
                    self.ip = u64::from_le_bytes([
                        self.instructions.instructions[self.ip+1],
                        self.instructions.instructions[self.ip+2],
                        self.instructions.instructions[self.ip+3],
                        self.instructions.instructions[self.ip+4],
                        self.instructions.instructions[self.ip+5],
                        self.instructions.instructions[self.ip+6],
                        self.instructions.instructions[self.ip+7],
                        self.instructions.instructions[self.ip+8]
                    ]) as usize - 1;
                },
                Command::Jz => {
                    if *self.stack.last().ok_or(MachineError::Stack)? == 0. {
                        self.ip = u64::from_le_bytes([
                            self.instructions.instructions[self.ip+1],
                            self.instructions.instructions[self.ip+2],
                            self.instructions.instructions[self.ip+3],
                            self.instructions.instructions[self.ip+4],
                            self.instructions.instructions[self.ip+5],
                            self.instructions.instructions[self.ip+6],
                            self.instructions.instructions[self.ip+7],
                            self.instructions.instructions[self.ip+8]
                        ]) as usize - 1;
                    } else {
                        self.ip += 8;
                    }
                },
                Command::Lt => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((a < b) as i64 as f64)
                },
                Command::Gt => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((a > b) as i64 as f64)
                }, 
                Command::Le => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((a <= b) as i64 as f64)
                },
                Command::Ge => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((a >= b) as i64 as f64)
                },
                Command::Eq => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((a == b) as i64 as f64)
                },
                Command::Add => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a + b)
                },
                Command::Sub => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a - b)
                },
                Command::Mul => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a * b)
                },
                Command::Div => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a / b)
                },
                Command::Neg => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(-a)
                },
                Command::Pow => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a.powf(b))
                },
                Command::And => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(((a != 0.) && (b != 0.)) as i64 as f64);
                },
                Command::Or => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(((a != 0.) || (b != 0.)) as i64 as f64);
                },
                Command::Xor => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(((a != 0.) ^ (b != 0.)) as i64 as f64);
                },
                Command::Not => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push((!(a != 0.)) as i64 as f64);
                },
                Command::Call => {
                    let func = GlobalFunction::try_from(u8::from_le_bytes([
                        self.instructions.instructions[self.ip+1],
                    ])).map_err(|_| MachineError::OpCode)?;
                    let arg_index = self.stack.pop().ok_or(MachineError::Stack)?.round() as u32;
                    let args = self.memory.access(arg_index).ok_or(MachineError::Memory)?.to_vec();
                    self.ip += 1;
                    self.ip += 1;
                    let return_val = match func.return_type() {
                        VariableType::Null => FunctionReturn::None,
                        VariableType::Float => {
                            self.stack.push(0.);
                            let index = self.stack.len()-1;
                            FunctionReturn::Float(&mut self.stack[index])
                        },
                        VariableType::List => {
                            let address = self.memory.allocate();
                            self.stack.push(address as f64);
                            FunctionReturn::List(self.memory.access_mut(address).unwrap())
                        },
                    };
                    return Ok(Some(FunctionCall{func, args, return_val}));
                },
                Command::Swp => {
                    let a = self.stack.pop().ok_or(MachineError::Stack)?;
                    let b = self.stack.pop().ok_or(MachineError::Stack)?;
                    self.stack.push(a);
                    self.stack.push(b);
                },
                Command::Pick => {
                    let index = self.stack.pop().ok_or(MachineError::Stack)?;
                    let index = (index.round() as u32) as usize;
                    if index > self.stack.len() - 1 {
                        return Err(MachineError::Stack)
                    }
                    self.stack.push(self.stack[self.stack.len() - index - 1]);
                },
                Command::Alc => {
                    self.stack.push(self.memory.allocate() as f64)
                },
                Command::Drop => {
                    let address = self.stack.pop().ok_or(MachineError::Stack)?.round() as u32;
                    self.memory.drop(address);
                },
                Command::Ld => {
                    let index = self.stack.pop().ok_or(MachineError::Stack)?.round() as u32;
                    let address = self.stack.last().ok_or(MachineError::Stack)?.round() as u32;
                    self.stack.push(self.memory.load(address, index).ok_or(MachineError::Memory)?);
                },
                Command::St => {
                    let index = self.stack.pop().ok_or(MachineError::Stack)?.round() as u32;
                    let item = self.stack.pop().ok_or(MachineError::Stack)?;
                    let address = self.stack.last().ok_or(MachineError::Stack)?.round() as u32;
                    self.memory.store(address, index, item).ok_or(MachineError::Memory)?;
                },
                Command::Stb => {
                    let item = self.stack.pop().ok_or(MachineError::Stack)?;
                    let address = self.stack.last().ok_or(MachineError::Stack)?.round() as u32;
                    self.memory.store_back(address, item).ok_or(MachineError::Memory)?;
                },
                Command::Roll => {
                    let dist = self.stack.pop().ok_or(MachineError::Stack)?.round() as usize;
                    let len = self.stack.len();
                    self.stack[(len - dist)..len].rotate_left(1);
                }
                Command::Rolr => {
                    let dist = self.stack.pop().ok_or(MachineError::Stack)?.round() as usize;
                    let len = self.stack.len();
                    self.stack[(len - dist)..len].rotate_right(1);
                },
            }
            self.ip += 1;
        }
        Ok(None)
    }
    
    pub fn reset(&mut self) {
        self.memory.reset();
        self.stack = vec![
            self.memory.allocate() as f64 // Empty argument list
        ];
        self.ip = 0;
    }
    
    pub fn as_address(&self, args: f64) -> Result<&[f64], MachineError> {
        self.memory.access(args.round() as u32).ok_or(MachineError::Memory)
    }
}