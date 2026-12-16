
// =================================
// Stack manipulation functions
// =================================

use rustc_hash::FxHashMap;
use sorted_vec::SortedSet;

use crate::{Command, compiler::ssa::{Branch, Location, ThetaIdentifier}};

use super::ssa::{Ssa, Instruction};

#[derive(Debug, Clone)]
enum Label {
    Local(usize),
    Function(String),
}

#[derive(Debug)]
pub(crate) struct Bytecode<'a> {
    ssa: &'a Ssa,
    bytecode: Vec<u8>,
    running_stack: Vec<Location>,
    labels: Vec<(usize, Label)>,
    written_branches: SortedSet<usize>,
}
impl<'a> Bytecode<'a> {
    pub fn new(ssa: &'a Ssa) -> Self {
        let mut bytecode = Self {
            ssa,
            bytecode: Vec::new(),
            running_stack: vec![Location::ip()],
            labels: Vec::new(),
            written_branches: SortedSet::new(),
        };
        for (instruction_index, (location, _)) in ssa.iter().enumerate() {
            bytecode.pop_unused(instruction_index);
            if bytecode.write_bytecode(location) {break;};
        }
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
                Some(loc) => if loc.is_local() { loc.index } else { return },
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

    /// Write an operation to bytecode. op indicates the name of the instruction. The function returns true if it's the last line
    fn write_bytecode(&mut self, op: u32) -> bool {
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
            Instruction::Power(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Pow as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Divide(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Div as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Multiply(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Mul as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Subract(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Sub as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::LessThan(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Lt as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::GreaterThan(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Gt as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Less(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Le as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Greater(op1, op2) => {
                self.set_state(&[*op1, *op2]);
                self.bytecode.push(Command::Ge as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Equal(op1, op2) => {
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
            Instruction::Negative(a) => {
                self.set_state(&[*a]);
                self.bytecode.push(Command::Not as u8);
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Load(adr, idx) => {
                self.set_state(&[*idx, *adr]);
                self.bytecode.push(Command::Ld as u8);
                self.running_stack.pop(); // Pop the index. Note that the addr remains in place
                self.running_stack.push(Location::local(op));
            },
            Instruction::Store(adr, idx, val) => {
                self.set_state(&[*idx, *val, *adr]);
                self.bytecode.push(Command::St as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::StoreBack(adr, val) => {
                self.set_state(&[*val, *adr]);
                self.bytecode.push(Command::Stb as u8);
                self.running_stack.pop();
                self.running_stack.pop();
                self.running_stack.push(Location::local(op));
            },
            Instruction::Call(func, arg) => {
                self.bytecode.push(Command::Nop as u8);
                dbg!(&self.running_stack);
                self.set_state(&[*arg]);
                self.bytecode.push(Command::Call as u8);
                self.bytecode.push(*func);
                self.running_stack.pop();
            },
            Instruction::LocalCall(name, args) => {
                // Push the IP
                let start_index = self.bytecode.len();
                self.bytecode.push(Command::Pip as u8);
                self.bytecode.push(Command::Push as u8);
                let replace_index = self.bytecode.len();
                self.bytecode.extend(0u64.to_le_bytes()); // How much to add
                self.bytecode.push(Command::Add as u8);
                self.running_stack.push(Location::ip());
                // Prepare arguments
                self.set_state(&[*args]);
                // Jump to code
                self.bytecode.push(Command::Jmp as u8);
                self.labels.push((self.bytecode.len(), Label::Function(name.to_owned())));
                self.bytecode.extend(0u64.to_le_bytes());
                // Simulate the fact that the function call pops the state, and bring the return value into memory
                self.running_stack.pop();// Args
                self.running_stack.pop();// IP
                self.running_stack.push(Location::local(op)); // Return
                let opcode_addition = (self.bytecode.len() - start_index - 1) as f64;
                self.bytecode.splice(replace_index..replace_index+8, opcode_addition.to_le_bytes());
                self.bytecode.push(Command::Nop as u8);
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
                        self.labels.push((jz_label, Label::Local(self.bytecode.len())));
                        self.set_state(&all_thetas.iter().map(|(_, old)| *old).collect::<Vec<_>>());
                        if let Some(label) = jmp_label {
                            self.labels.push((label, Label::Local(self.bytecode.len())));
                        }
                        for i in 0..all_thetas.len() {
                            let index = self.running_stack.len() - 1 - i;
                            self.running_stack[index] = all_thetas[i].0;
                        }
                    },
                    Branch::Loop(ssa) => {
                        // Embed the branch code, with branching logic
                        let start = self.bytecode.len() as u64;
                        let mut code = self.compile_branch(&ssa);
                        self.embed_branch(&mut code);
                        self.bytecode.push(Command::Jmp as u8);
                        self.bytecode.extend(start.to_le_bytes());
                    },
                }
                self.written_branches.push(*branch);
            },
            Instruction::Return(return_value) => {
                self.dump_scope(Some(*return_value));

                // Make sure the IP is on top
                if !self.running_stack.last().unwrap().is_ip() {
                    self.bytecode.push(Command::Swp as u8);
                    let length = self.running_stack.len();
                    self.running_stack.swap(length-1, length-2);
                }
                if !self.running_stack.last().unwrap().is_ip() {
                    panic!("Stack ran out of control");
                }
                self.bytecode.push(Command::Jpop as u8);
                self.running_stack.pop();
                return true;
            },
        }
        false
    }

    /// Dump all scope not relevant for the return statement. Op is the operation of the return variable.
    fn dump_scope(&mut self, return_value: Option<Location>) {
        let mut desired_deletions = self.get_local_stack_len() as isize;
        if return_value.is_some() {
            desired_deletions -= 1;
        }
        while desired_deletions > 0 {
            let top_item = *self.running_stack.last().unwrap();

            let mut preserve = top_item.is_ip();
            if let Some(loc) = return_value {
                if top_item == loc {
                    preserve = true;
                }
            }

            if preserve {
                let n_roll = self.get_local_stack_len();
                if n_roll == 2 {
                    self.bytecode.push(Command::Swp as u8);
                } else {
                    self.bytecode.push(Command::Push as u8);
                    self.bytecode.extend(&(self.get_local_stack_len() as f64).to_le_bytes());
                    self.bytecode.push(Command::Roll as u8);
                }
                self.roll(n_roll, 1);
                continue
            }
            self.bytecode.push(Command::Pop as u8);
            self.running_stack.pop();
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

    fn compile_branch(&self, ssa: &'a Ssa) -> Bytecode<'a> {
        // Compile the bytecode
        let mut bytecode = Self {
            ssa,
            bytecode: Vec::new(),
            running_stack: self.running_stack.iter().map(|l| l.graduate()).collect(),
            labels: Vec::new(),
            written_branches: SortedSet::new(),
        };
        for (instruction_index, (location, _)) in ssa.iter().enumerate() {
            bytecode.pop_unused(instruction_index);
            if bytecode.write_bytecode(location) { break; };
        }
        bytecode.dump_scope(None);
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
        for (call_pos, label) in &bytecode.labels {
            self.labels.push((call_pos + offset, label.clone()));
        }
    }

    pub fn replace_labels(&mut self, locations: &FxHashMap<String, usize>, local_offset: usize) {
        for (loc, label) in self.labels.drain(..) {
            let pos = match label {
                Label::Local(i) => local_offset + i,
                Label::Function(name) => locations[&name],
            } as u64;
            self.bytecode.splice(loc..loc+8, pos.to_le_bytes());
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
                Some(*var)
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