
// =================================
// Stack manipulation functions
// =================================

use rustc_hash::FxHashMap;
use sorted_vec::SortedSet;

use crate::{Command, compiler::ssa::{Branch, Location, ThetaIdentifier}};

use super::ssa::{Ssa, Instruction};

#[derive(Debug)]
pub(crate) struct Bytecode<'a> {
    ssa: &'a Ssa,
    bytecode: Vec<u8>,
    running_stack: Vec<Location>,
    functions: Vec<(usize, String)>,
    written_branches: SortedSet<usize>,
}
impl<'a> Bytecode<'a> {
    pub fn new(ssa: &'a Ssa) -> Self {
        dbg!(ssa);
        let mut bytecode = Self {
            ssa,
            bytecode: Vec::new(),
            running_stack: Vec::new(),
            functions: Vec::new(),
            written_branches: SortedSet::new(),
        };
        for (instruction_index, (location, _)) in ssa.iter().enumerate() {
            bytecode.pop_unused(instruction_index);
            bytecode.write_bytecode(location);
        }
        bytecode.dump_scope();
        bytecode
    }

    pub fn len(&self) -> usize {
        self.bytecode.len()
    }
    pub fn code(&self) -> &[u8] {
        &self.bytecode
    }

    /// Pop all the unused items in the stack until a used item is at top
    fn pop_unused(&mut self, instruction_index: usize) {
        loop {
            let top_instruction = match self.running_stack.last() {
                Some(loc) => if loc.tier == 0 { loc.index } else { return },
                None => return
            };
            let last_used = match self.ssa {
                Ssa::Ordered { last_used, .. } => last_used,
                Ssa::Unordered { .. } => unreachable!(),
            };
            match last_used.get(&top_instruction) {
                Some(index) => if *index >= instruction_index as u32 { return },
                None => ()
            };
            self.pop();
        }
    }

    /// Write an operation to bytecode. op indicates the name of the instruction
    fn write_bytecode(&mut self, op: u32) {
        let instruction = &self.ssa.instructions[&op];
        match instruction {
            Instruction::Argument => self.running_stack.push(Location::local(op)),
            Instruction::LiteralVector(items) => {
                self.bytecode.push(Command::Alc as u8);
                for item in items {
                    self.bytecode.push(Command::Push as u8);
                    self.bytecode.extend(&item.to_le_bytes());
                    self.bytecode.push(Command::Stb as u8);
                }
                self.running_stack.push(Location::local(op));
            },
            Instruction::LiteralFloat(f) => {
                self.bytecode.push(Command::Push as u8);
                self.bytecode.extend(&f.to_le_bytes());
                self.running_stack.push(Location::local(op));
            },
            Instruction::Add(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Add as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Pow(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Pow as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Div(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Div as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Mul(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Mul as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Sub(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Sub as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Lt(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Lt as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Gt(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Gt as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Le(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Le as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Ge(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Ge as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Eq(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Eq as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::And(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::And as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Or(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Or as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Xor(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Xor as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Not(a) => {
                self.set_state(&[*a]);
                self.bytecode.push(Command::Not as u8);
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Neg(a) => {
                self.set_state(&[*a]);
                self.bytecode.push(Command::Not as u8);
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Ld(adr, idx) => {
                self.set_state(&[*idx, *adr]);
                self.bytecode.push(Command::Ld as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::St(adr, idx, val) => {
                self.set_state(&[*idx, *val, *adr]);
                self.bytecode.push(Command::St as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Stb(adr, val) => {
                self.set_state(&[*val, *adr]);
                self.bytecode.push(Command::Stb as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Call(func, arg) => {
                self.set_state(&[*arg]);
                self.bytecode.push(Command::Call as u8);
                self.bytecode.push(*func);
                self.running_stack.pop();
            },
            Instruction::LocalCall(name, args) => {
                self.set_state(&[*args]);
                self.functions.push((self.bytecode.len(), name.to_owned()));
                self.running_stack.pop();
            },
            Instruction::Theta(branch, _) => if !self.written_branches.contains(branch) {
                match &self.ssa.branches[*branch] {
                    Branch::If(condition, ssa) => {
                        self.set_state(&[*condition]);
                        
                        // Write the jump statement if the condition is false.
                        self.bytecode.push(Command::Jz as u8);
                        let jz_label = self.bytecode.len();
                        self.bytecode.extend(0u64.to_le_bytes());
                            
                        // Add the true block
                        let mut code = self.compile_branch(&ssa);
                        self.embed_branch(&mut code);
                        let all_thetas = self.get_all_thetas(*branch, &code.running_stack);
                        let jmp_label = if all_thetas.is_empty() {
                            None
                        } else {
                            self.bytecode.push(Command::Jmp as u8); // jump to skip the false block
                            let jmp_label = self.bytecode.len();
                            self.bytecode.extend(0u64.to_le_bytes());
                            Some(jmp_label)
                        };

                        // Add the false block
                        self.bytecode.splice(jz_label..jz_label+8, (self.bytecode.len() as u64).to_le_bytes());
                        self.set_state(&all_thetas.iter().map(|(_, old)| *old).collect::<Vec<_>>());
                        if let Some(label) = jmp_label {
                            self.bytecode.splice(label..label+8, (self.bytecode.len() as u64).to_le_bytes());
                        }
                        for i in 0..all_thetas.len() {
                            let index = self.running_stack.len() - 1 - i;
                            self.running_stack[index] = all_thetas[i].0;
                        }
                    },
                    Branch::Loop(ssa) => {
                        // Embed the branch code, with branching logic
                        let start = self.bytecode.len() as u64;
                        let mut code = self.compile_branch_no_return(&ssa);
                        self.embed_branch(&mut code);
                        self.bytecode.push(Command::Jmp as u8);
                        self.bytecode.extend(start.to_le_bytes());
                    },
                }
                self.written_branches.push(*branch);
            },
        }
    }

    /// Dump all scope not relevant for the return statement. Op is the operation of the return variable.
    fn dump_scope(&mut self) {
        let n_return_variable = match self.ssa.return_variable {
            Some(_) => 1,
            None => 0,
        };
        let mut desired_deletions = (self.get_local_stack_len() - n_return_variable) as isize;
        while desired_deletions > 0 {
            if let Some(v) = self.ssa.return_variable {
                if *self.running_stack.last().unwrap() == v {
                    let n_roll = self.get_local_stack_len();
                    if n_roll == 2 {
                        self.bytecode.push(Command::Swp as u8);
                    } else {
                        self.bytecode.push(Command::Push as u8);
                        self.bytecode.extend(&(self.get_local_stack_len() as f64).to_le_bytes());
                        self.bytecode.push(Command::Roll as u8);
                    }
                    self.roll(n_roll, 1);
                }
            }
            desired_deletions -= 1;
        }
    }

    /// Get the length of the local component of the stack. Assumes all the nonlocal variables are at the end
    fn get_local_stack_len(&self) -> usize {
        let mut local = 0;
        for s in &self.running_stack {
            if s.is_local() { local += 1; }
        }
        local
    }

    fn compile_branch_no_return(&self, ssa: &'a Ssa) -> Bytecode<'a> {
        if ssa.return_variable.is_some() {
            panic!("Called compile_branch_no_return for an SSA that does return");
        }
        self.compile_branch(ssa) // The operation index doesn't matters
    }

    fn compile_branch(&self, ssa: &'a Ssa) -> Bytecode<'a> {
        // Compile the bytecode
        let mut bytecode = Self {
            ssa,
            bytecode: Vec::new(),
            running_stack: self.running_stack.iter().map(|l| l.graduate()).collect(),
            functions: Vec::new(),
            written_branches: SortedSet::new(),
        };
        for (instruction_index, (location, _)) in ssa.iter().enumerate() {
            bytecode.pop_unused(instruction_index);
            bytecode.write_bytecode(location);
        }
        bytecode.bytecode.push(Command::Nop as u8); // TODO
        bytecode.dump_scope();
        bytecode.bytecode.push(Command::Nop as u8); // TODO
        bytecode
    }

    /// Add code to set final state to the desired value
    fn roll_scope_names(&mut self, variable_names: &[String]) {
        let mut final_state = Vec::new();
        for name in variable_names {
            match self.ssa.declared_variables.get(name) {
                Some(loc) => final_state.push(*loc),
                None => unreachable!()
            }
        };
        self.roll_state(&final_state);
    }

    /// Insert the branch into the bytecode
    fn embed_branch(&mut self, bytecode: &mut Bytecode) {
        let offset = self.bytecode.len();
        self.bytecode.append(&mut bytecode.bytecode);
        for (call_pos, name) in &bytecode.functions {
            self.functions.push((call_pos + offset, name.to_owned()));
        }
    }

    pub fn replace_calls(&mut self, locations: &FxHashMap<String, usize>) {
        for (pos, name) in &self.functions {
            let location_bytes = (locations[name] as u32).to_le_bytes();
            self.bytecode[pos + 0] = location_bytes[0];
            self.bytecode[pos + 1] = location_bytes[1];
            self.bytecode[pos + 2] = location_bytes[2];
            self.bytecode[pos + 3] = location_bytes[3];
        }
    }

    /// Sets the state of the stack so that the first listed item is at the top, the second is next, etc.
    fn set_state(&mut self, target: &[Location]) {
        for op in target.iter().rev() {
            let top = self.running_stack.last();
            if top == Some(op) {
                self.bytecode.push(Command::Dup as u8);
                self.running_stack.push(*op);
            } else {
                let pos = self.running_stack.len() - self.running_stack.iter().position(|i| i == op).unwrap() - 1;
                self.bytecode.push(Command::Push as u8);
                self.bytecode.extend(&(pos as f64).to_le_bytes());
                self.bytecode.push(Command::Pick as u8);
                self.running_stack.push(*op);
            }
        }
        // OPTIMIZE
    }

    /// Roll the top n items in the stack by shift
    fn roll(&mut self, n: usize, shift: usize) {
        let length = self.running_stack.len();
        if shift == 0 {return;}
        if n == 1 {return;}
        if n == 2 {
            self.bytecode.push(Command::Swp as u8);
            self.running_stack.swap(length-1, length-2);
            return;
        }
        if shift < n/2 {
            for _ in 0..shift {
                self.bytecode.push(Command::Push as u8);
                self.bytecode.extend((n as f64).to_le_bytes());
                self.bytecode.push(Command::Roll as u8);
            }
            self.running_stack[length-n..].rotate_right(shift);
        } else {
            for _ in 0..(n - shift) {
                self.bytecode.push(Command::Push as u8);
                self.bytecode.extend((n as f64).to_le_bytes());
                self.bytecode.push(Command::Rolr as u8);
            }
            self.running_stack[length-n..].rotate_left(n - shift);
        }
    }

    fn pop(&mut self) -> Location {
        let op = self.running_stack.last().unwrap();
        match self.ssa.types[op] {
            crate::bytecode::VariableType::Null => unreachable!(),
            crate::bytecode::VariableType::Float => self.bytecode.push(Command::Pop as u8),
            crate::bytecode::VariableType::List => self.bytecode.push(Command::Drop as u8),
        };
        self.running_stack.pop().unwrap()
    }

    fn roll_state(&mut self, target: &[Location]) {
        // Roll until the target is matched, building up from the back
        for (n_chars, var) in target.iter().enumerate().rev() {
            let stack_start = self.running_stack.len()-n_chars;
            let pos = self.running_stack[stack_start..].iter().position(|v| v==var).unwrap();
            let dist_from_n = self.running_stack.len() - pos - 1;
            let shift = (dist_from_n + 1) % n_chars;
            self.roll(n_chars, shift);
            dbg!(self.running_stack.last().unwrap());
            dbg!(var);
        }
    }

    /// Gets the variable names of all the thetas 
    fn get_theta_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for var in &self.running_stack {
            let theta_var = if var.is_local() {
                match self.ssa.return_variable {
                    Some(v) => if *var == v { None } else { Some(*var) },
                    None => { Some(*var) },
                }
            } else {
                None
            };

            if let Some(var) = theta_var {
                // The variable is a theta. What is its name?
                for (name, loc) in &self.ssa.declared_variables {
                    if *loc == var {
                        names.push(name.to_owned());
                        break; 
                    }
                }
            }
        }
        names
    }

    /// Get the list of new and old locations in the global scope, in the order of the local scope
    fn get_all_thetas(&self, branch: usize, local_scope: &[Location]) -> Vec<(Location, Location)> {
        let mut all_thetas = Vec::new();
        for (_, instruction) in self.ssa.iter() {
            if let Instruction::Theta(b, ident) = instruction {
                if *b != branch {continue;}
                if let ThetaIdentifier::Declared(global_scope_new, global_scope_old, branch) = ident {
                    all_thetas.push((*global_scope_new, *global_scope_old, *branch));
                }
            }
        }

        let mut globals = Vec::new();
        for s in local_scope {
            for (global_scope_new, global_scope_old, branch) in &all_thetas {
                if *branch == *s {
                    globals.push((*global_scope_new, *global_scope_old));
                    break
                }
            }
        }
        globals
    }
}