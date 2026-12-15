mod ssa_data;
mod ordering;

use crate::bytecode::VariableType;
pub(crate) use ordering::Ssa;

#[derive(Clone, Debug)]
pub enum ThetaIdentifier {
    /// A previously named variable. The data is the original locaton, and location in branch
    Declared(Location, Location, Location),
    /// An action
    Action,
}

#[derive(Clone, Debug)]
pub enum Instruction {
    Argument,
    LiteralVector(Vec<f64>),
    LiteralFloat(f64),

    Call(u8, Location),
    LocalCall(String, Location),
    /// Branch index, variable theta name
    Theta(usize, ThetaIdentifier),

    Ld(Location, Location), // Get index B f vector A
    St(Location, Location, Location), // Store C in index B of vector A 
    Stb(Location, Location), // Store C in back of vector A 
    
    Lt(Location, Location),
    Gt(Location, Location),
    Le(Location, Location), 
    Ge(Location, Location), 
    Eq(Location, Location),
    
    And(Location, Location),
    Or(Location, Location),
    Xor(Location, Location),
    Not(Location),

    Add(Location, Location),
    Sub(Location, Location),
    Mul(Location, Location),
    Div(Location, Location),
    Neg(Location),
    Pow(Location, Location),
    Return(Location),
}
impl Instruction {
    /// Return false if an instruction can be removed without changing the program functionality
    pub fn is_action(&self) -> bool {
        match &self {
            Instruction::Call(_, _) => true,
            Instruction::Return(_) => true,
            Instruction::LocalCall(_, _) => true,
            Instruction::Argument => true,
            Instruction::Theta(_, identifier) => match identifier {
                ThetaIdentifier::Action => true,
                _ => false,
            }
            _ => false,
        }
    }
    /// Get the variable type of an instruction's return value
    pub fn typ(&self) -> VariableType {
        match &self {
            Instruction::Argument | Instruction::LiteralVector(_) | Instruction::St(_, _, _) | Instruction::Stb(_, _) => VariableType::List,
            Instruction::Ld(_, _) | Instruction::LiteralFloat(_) | Instruction::Lt(_, _) | Instruction::Gt(_, _) | 
            Instruction::Le(_, _) |  Instruction::Ge(_, _) | Instruction::Eq(_, _) | Instruction::And(_, _) |
            Instruction::Or(_, _) | Instruction::Xor(_, _) | Instruction::Not(_) | Instruction::Add(_, _) | 
            Instruction::Sub(_, _) | Instruction::Mul(_, _) | Instruction::Div(_, _) | Instruction::Neg(_) | 
            Instruction::Pow(_, _) => VariableType::Float,
            Instruction::Return(_) => VariableType::Null,
            Instruction::Call(_, _) | Instruction::Theta(_, _) | Instruction::LocalCall(_, _) => unreachable!(),
        }
    }
    fn get_var_dependencies(&self) -> Vec<Location> {
        match &self {
            Instruction::Argument | Instruction::LiteralVector(_) | Instruction::LiteralFloat(_) => vec![],
            Instruction::Theta(_, _) => unreachable!(),
            Instruction::Call(_, a) | Instruction::LocalCall(_, a) | Instruction::Not(a) | Instruction::Neg(a) |
            Instruction::Return(a) => {
                vec![*a]
            },
            Instruction::Ld(a, b) | Instruction::Stb(a, b) | Instruction::Lt(a, b) | Instruction::Gt(a, b) |
            Instruction::Le(a, b) | Instruction::Ge(a, b) | Instruction::Eq(a, b) | Instruction::And(a, b) |
            Instruction::Or(a, b) | Instruction::Xor(a, b) | Instruction::Add(a, b) | Instruction::Sub(a, b) |
            Instruction::Mul(a, b) | Instruction::Div(a, b) | Instruction::Pow(a, b) => {
                vec![*a, *b]
            },
            Instruction::St(a, b, c) => {
                vec![*a, *b, *c]
            },
        }
    }
}

#[derive(Clone)]
pub(super) enum Branch {
    /// ((body code, if condition), else code)
    If(Location, Ssa),
    Loop(Ssa),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Location {
    pub tier: u32,
    pub index: u32,
    ip: bool,
}
impl Location {
    pub fn local(index: u32) -> Self {
        Self {
            tier: 0,
            index,
            ip: false,
        }
    }
    pub fn ip() -> Self {
        Self {
            tier: 0,
            index: u32::MAX/2,
            ip: true,
        }
    }
    /// Convert from local to global
    pub fn graduate(&self) -> Self{
        Self {
            tier: self.tier + 1,
            index: self.index,
            ip: self.ip,
        }
    }
    /// Convert from global to local
    pub fn demote(&self) -> Self{
        Self {
            tier: self.tier - 1,
            index: self.index,
            ip: self.ip,
        }
    }
    pub fn is_local(&self) -> bool {
        (self.tier==0 || self.tier == u32::MAX) && !self.ip
    }
    pub fn is_ip(&self) -> bool {
        self.ip
    }
}
impl std::fmt::Debug for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.tier == 0 {
            write!(f, "{:04}", self.index)
        } else {
            write!(f, "{}_{:04}", self.tier, self.index)
        }
    }
}
impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.tier == 0 {
            write!(f, "{:04}", self.index)
        } else {
            write!(f, "{}_{:04}", self.tier, self.index)
        }
    }
}

