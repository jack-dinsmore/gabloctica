use rustc_hash::FxHashMap;
use sorted_vec::SortedSet;

use crate::{bytecode::{FUNCTION_MAP_LOWER, VariableType}, compiler::{Function, ssa::{Branch, Instruction, Location, Ssa, ThetaIdentifier}}, parser::SyntaxNode};


#[derive(Clone)]
pub(crate) struct SsaData {
    pub instructions: FxHashMap<u32, Instruction>,
    pub types: FxHashMap<Location, VariableType>,
    pub declared_variables: FxHashMap<String, Location>,
    pub branches: Vec<Branch>, // The hash map maps from the local block variable to the main block variable
    instruction_counter: u32,
    return_type: VariableType
}
impl SsaData {
    pub fn new(node: &SyntaxNode, arguments: &FxHashMap<String, VariableType>, available_functions: &FxHashMap<String, Function>, return_type: VariableType) -> Result<Self, String> {
        let mut data = Self {
            instructions: FxHashMap::default(),
            types: FxHashMap::default(),
            declared_variables: FxHashMap::default(),
            instruction_counter: 0,
            branches: Vec::new(),
            return_type,
        };

        // Process arguments
        let arg_array = data.push_instruction(Instruction::Argument);
        for (i, (name, _typ)) in arguments.iter().enumerate() {
            let index = data.push_instruction(Instruction::LiteralFloat(i as f64));
            let arg = data.push_instruction(Instruction::Load(arg_array, index));
            data.declared_variables.insert(name.to_owned(), arg);
        }
        data.process_node(node, available_functions)?;
        data.finish()?;

        Ok(data)
    }

    /// Add a node to the SSA
    fn process_node(&mut self, node: &SyntaxNode, available_functions: &FxHashMap<String, Function>) -> Result<Location, String> {
        Ok(match node {
            // Non-if statement block
            SyntaxNode::Block(header, body) => {
                match &**header {
                    SyntaxNode::Unclassified(token) => {
                        // loop
                        match token.get_inner().as_str() {
                            "loop" => {
                                let ssa = self.compile_branch_ssa(body, available_functions)?;
                                self.branches.push(Branch::Loop(ssa));
                            },
                            _ => {return node.raise(&format!("Invalid keyword `{}`", token.get_inner()));}
                        }

                    },
                    _ => {return node.raise("Invalid syntax 16");}
                };
                Location::local(self.instruction_counter-1)
            },
            // If statement
            SyntaxNode::IfChain(nodes) => {
                let mut if_condition = None;
                for node in nodes {
                    match node {
                        SyntaxNode::Block(predicate, body) => {
                            match &mut *predicate.clone() {
                                SyntaxNode::Adjacent(nodes) => {
                                    if let Some(SyntaxNode::Unclassified(t)) = nodes.first() {
                                        if t == "else" {
                                            if nodes.len() != 3 { return node.raise("If else statements must contain exactly one conditon"); }
                                            if let SyntaxNode::Unclassified(t) = &nodes[1] {
                                                if t != "if" { return node.raise("Expected if"); }
                                            } else {return node.raise("Expected if");}
                                            
                                            // Process the if else condition
                                            match if_condition {
                                                Some(old_condition) => {
                                                    let new_condition = self.process_node(&nodes[2], available_functions)?;
                                                    let anded = self.push_instruction(Instruction::And(new_condition, old_condition));
                                                    let ssa = self.compile_branch_ssa(body, available_functions)?;
                                                    self.branches.push(Branch::If(anded, ssa));
                                                    if_condition = Some(anded);
                                                },
                                                None => { return node.raise("If else statements must follow if"); }
                                            }
                                        } else if t == "if" {
                                            if nodes.len() != 2 { return node.raise("If statements must contain exactly one condition"); }
                                            // Process the if
                                            let new_condition = self.process_node(&nodes[1], available_functions)?;
                                            let ssa = self.compile_branch_ssa(body, available_functions)?;
                                            self.branches.push(Branch::If(new_condition, ssa));
                                            if_condition = Some(new_condition);

                                        } else {
                                            return node.raise("If or else expected");
                                        }
                                    }
                                }
                                SyntaxNode::Unclassified(t) => {
                                    if t != "else" {
                                        return node.raise("Else expected");
                                    }
                                    // Process the else
                                    match if_condition {
                                        Some(old_condition) => {
                                            let notted = self.push_instruction(Instruction::Not(old_condition));
                                            let ssa = self.compile_branch_ssa(body, available_functions)?;
                                            self.branches.push(Branch::If(notted, ssa))
                                        },
                                        None => return node.raise("Else statements must follow if"),
                                    }
                                }
                                _ => unreachable!()
                            };
                        },
                        _ => unreachable!()
                    }
                }
                Location::local(self.instruction_counter-1)
            },
            // Keyword phrase, function call, or just a bunch of commands
            SyntaxNode::Adjacent(nodes) => {
                match &nodes[0] {
                    SyntaxNode::Unclassified(text) => match text.get_inner().as_str() {
                        // There aren't any keywords yet
                        "return" => {
                            if nodes.len() != 2 {
                                return node.raise("Invalid syntax 101");
                            }
                            let return_value = self.process_node(&nodes[1], available_functions)?;
                            let return_type = self.types[&return_value];
                            match (self.return_type, return_type) {
                                (VariableType::Float, VariableType::Null) |
                                (VariableType::Float, VariableType::Float) |
                                (VariableType::List, VariableType::List) => (),
                                (VariableType::List, _) => {return node.raise("This function must return a list");}
                                (VariableType::Float, _) => {return node.raise("This function must return a float");}
                                (VariableType::Null, _) => {unreachable!();}
                            }
                            match return_type {
                                VariableType::Null => {
                                    let return_value = self.push_instruction(Instruction::LiteralFloat(0.));
                                    self.push_instruction(Instruction::Return(return_value))
                                },
                                _ => {
                                    self.push_instruction(Instruction::Return(return_value))
                                },
                            }
                        },
                        _ => {
                            // Function call or index
                            if nodes.len() != 2 {
                                return node.raise("Invalid syntax 18");
                            }
                            match &nodes[1] {
                                SyntaxNode::Parenthesis("(", arguments) => {
                                    // Function call
                                    let arguments: &[SyntaxNode] = match &**arguments {
                                        SyntaxNode::List(",", nodes) => {
                                            nodes
                                        },
                                        SyntaxNode::Adjacent(tokens) => if tokens.is_empty() {
                                            // There were no arguments
                                            &[]
                                        } else {
                                            // There was a single argument
                                            std::slice::from_ref(arguments)
                                        },
                                        _ => {
                                            // There was a single argument
                                            std::slice::from_ref(arguments)
                                        }
                                    };

                                    // Set up argument vector
                                    let mut arg_v = self.push_instruction(Instruction::LiteralVector(Vec::new()));
                                    for argument in arguments {
                                        let node = self.process_node(argument, available_functions)?;
                                        arg_v = self.push_instruction(Instruction::StoreBack(arg_v, node));
                                    }
                                    
                                    // Call the function
                                    let first = text.get_inner();
                                    match FUNCTION_MAP_LOWER.get(first) {
                                        Some(f) => {
                                            let typ = f.return_type();
                                            self.push_instruction_typ(Instruction::Call(*f as u8, arg_v), typ)
                                        },
                                        None => match available_functions.get(first) {
                                            Some(f) => {
                                                self.push_instruction_typ(Instruction::LocalCall(f.name.clone(), arg_v), f.return_type)
                                            },
                                            None => {return node.raise(&format!("Unrecognized function {}", first));},
                                        }
                                    }
                                },
                                SyntaxNode::Parenthesis("[", index) => {
                                    let vec = self.process_node(&nodes[0], available_functions)?;
                                    let index = self.process_node(index, available_functions)?;
                                    self.push_instruction(Instruction::Load(vec, index))
                                },
                                _ => {return node.raise("Invalid function call 1");}
                            }
                        },
                    },
                    _ => {
                        let mut value = Location::local(0);
                        for node in nodes {
                            value = self.process_node(node, available_functions)?;
                        }
                        value
                    }
                }
            },
            SyntaxNode::Unclassified(token) => {
                match self.declared_variables.get(token.get_inner()) {
                    Some(n) => *n,
                    None => {return node.raise(&format!("Undeclared variable {}", token.get_inner()));},
                }
            }
            // Usually some kind of assignment
            SyntaxNode::Binop(op, a, b) => {
                let b_var = self.process_node(b, available_functions)?;
                let a_name = match &**a {
                    SyntaxNode::Unclassified(token) => Some(token.get_inner()),
                    _ => None
                };
                match *op {
                    // Handle equal sign
                    "=" => {
                        let a_name = a_name.ok_or(a.raise_str("Invalid syntax 19"))?;
                        self.declared_variables.insert(a_name.clone(), b_var);
                        b_var
                    },
                    // Handle assignment operators
                    "+=" | "-=" | "*=" | "/=" => {
                        let a_name = a_name.ok_or(a.raise_str("Invalid syntax 20"))?;
                        let a_var = self.process_node(b, available_functions)?;
                        let result = match *op {
                            "+=" => self.push_instruction(Instruction::Add(a_var, b_var)),
                            "-=" => self.push_instruction(Instruction::Add(a_var, b_var)),
                            "*=" => self.push_instruction(Instruction::Add(a_var, b_var)),
                            "/=" => self.push_instruction(Instruction::Add(a_var, b_var)), 
                            _ => unreachable!()
                        };
                        *self.declared_variables.get_mut(a_name).unwrap() = result;
                        result
                    },
                    _ => {
                        // Handle not assignment operators
                        let a_var = self.process_node(a, available_functions)?;
                        match *op {
                            ">" => self.push_instruction(Instruction::GreaterThan(a_var, b_var)),
                            "<" => self.push_instruction(Instruction::LessThan(a_var, b_var)),
                            ">=" => self.push_instruction(Instruction::Greater(a_var, b_var)),
                            "<=" => self.push_instruction(Instruction::Less(a_var, b_var)),
                            "==" => self.push_instruction(Instruction::Equal(a_var, b_var)),
                            "&&" => self.push_instruction(Instruction::And(a_var, b_var)),
                            "||" => self.push_instruction(Instruction::Or(a_var, b_var)),
                            "^" => self.push_instruction(Instruction::Xor(a_var, b_var)),
                            "+" => self.push_instruction(Instruction::Add(a_var, b_var)),
                            "-" => self.push_instruction(Instruction::Subract(a_var, b_var)),
                            "*" => self.push_instruction(Instruction::Multiply(a_var, b_var)),
                            "/" => self.push_instruction(Instruction::Divide(a_var, b_var)),
                            "**" => self.push_instruction(Instruction::Power(a_var, b_var)),
                            _ => {return node.raise(&format!("Unrecognized binary operation {}", op));},
                        }
                    }
                }
            },
            // Usually some kind of assignment
            SyntaxNode::Unop(op, a) => {
                let a_var = self.process_node(a, available_functions)?;
                match *op {
                    "!" => self.push_instruction(Instruction::Not(a_var)),
                    "-" => self.push_instruction(Instruction::Negative(a_var)),
                    _ => {return a.raise(&format!("Unrecognized unary operation {}", op));},
                }
            },
            // Usually some kind of assignment
            SyntaxNode::Number(t) => {
                self.push_instruction(Instruction::LiteralFloat(*t.get_inner()))
            },
            SyntaxNode::Parenthesis(c, node) => {
                match *c {
                    "[" => {
                        if let SyntaxNode::List(",", nodes) = &**node {
                            let mut dynamic_entries = Vec::new();
                            let mut literal = Vec::new();
                            for node in nodes {
                                match node {
                                    SyntaxNode::Number(token) => {
                                        literal.push(*token.get_inner());
                                    },
                                    _ => {
                                        dynamic_entries.push((literal.len(), self.process_node(node, available_functions)?));
                                        literal.push(0.);
                                    }
                                }
                            }
                            let mut vec = self.push_instruction(Instruction::LiteralVector(literal));
                            for (index, entry) in dynamic_entries {
                                let index = self.push_instruction(Instruction::LiteralFloat(index as f64));
                                vec = self.push_instruction(Instruction::Store(vec, index, entry));
                            }
                            vec
                        } else {
                            return node.raise("Brackets must contain a list");
                        }
                    },
                    _ => {return node.raise(&format!("Lines cannot start with {}", c));}
                }
            },
            SyntaxNode::List(_, _) => { return node.raise("Lines cannot start with a list"); },
        })
    }

    fn push_instruction(&mut self, instruction: Instruction) -> Location {
        let typ = match &instruction {
            Instruction::Theta(_, v) => match v {
                ThetaIdentifier::Declared(_, global_old, _) => self.types[global_old],
                ThetaIdentifier::Action => VariableType::Null,
            },
            _ => instruction.typ(),
        };
        self.push_instruction_typ(instruction, typ)
    }

    fn push_instruction_typ(&mut self, instruction: Instruction, typ: VariableType) -> Location {
        self.instructions.insert(self.instruction_counter, instruction);
        self.types.insert(Location::local(self.instruction_counter), typ);
        self.instruction_counter += 1;
        Location::local(self.instruction_counter - 1)
    }

    /// Compile an SSA from code in a branch, returning code and the theta variables
    fn compile_branch_ssa(&mut self, node: &SyntaxNode, available_functions: &FxHashMap<String, Function>) -> Result<Ssa, String> {
        let declared_variables = FxHashMap::from_iter(self.declared_variables.iter().map(|(k, v)| (k.to_owned(), v.graduate())));
        let types = FxHashMap::from_iter(self.types.iter().map(|(k, v)| (k.graduate(), *v)));
        let mut data = Self {
            instructions: FxHashMap::default(),
            declared_variables,
            types,
            instruction_counter: 0,
            branches: Vec::new(),
            return_type: self.return_type,
        };
        data.process_node(node, available_functions)?;

        let branch_index = self.branches.len();

        // Find all the external variables written to and change the theta
        for (name, loc) in data.declared_variables.iter() {
            if loc.is_local() {
                if self.declared_variables.contains_key(name) {
                    // The variable was overwritten
                    let global_old = self.declared_variables[name];
                    let global_new = Location::local(self.instruction_counter);
                    let global_new = self.push_instruction(Instruction::Theta(branch_index, ThetaIdentifier::Declared(global_new, global_old, *loc)));
                    // N.B. global_new equals global_new
                    *self.declared_variables.get_mut(name).unwrap() = global_new;
                }
            }
        }

        if data.is_action() {
            self.push_instruction(Instruction::Theta(branch_index, ThetaIdentifier::Action));
        }
    
        Ok(Ssa::Unordered { data })
    }

    pub fn get_used_functions(&self) -> Vec<String> {
        let mut funcs = SortedSet::new();
        for command in self.instructions.values() {
            match &command {
                Instruction::LocalCall(name, _) => {funcs.push(name.clone());},
                _ => ()
            };
        }
        let mut funcs = funcs.to_vec();
        
        for branch in &self.branches {
            match branch {
                Branch::If(_, ssa) | Branch::Loop(ssa) => funcs.append(&mut ssa.get_used_functions()),
            }
        }

        funcs
    }
    
    // Determine if this function is removable completely    
    fn is_action(&self) -> bool {
        for instruction in self.instructions.values() {
            if let Instruction::Call(_, _) = instruction {
                return true;
            }
        }
        false
    }

    /// Finish the SSA by adding a return statement to the end
    fn finish(&mut self) -> Result<(), String> {
        let return_value = self.push_instruction(Instruction::LiteralFloat(0.));
        self.push_instruction(Instruction::Return(return_value));
        Ok(())
    }
}
impl std::fmt::Debug for SsaData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Ssa (")?;
        writeln!(f, "CORE")?;
        let indices = SortedSet::from_unsorted(self.instructions.keys().collect());
        for index in indices {
            writeln!(f, "|    {:04} {:?}", index, self.instructions[index])?;
        }
        for (branch_index, branch) in self.branches.iter().enumerate() {
            writeln!(f, "BRANCH {}", branch_index)?;
            match branch {
                Branch::If(variable, ssa) => {
                    writeln!(f, "IF {}", variable)?;
                    let indices = SortedSet::from_unsorted(ssa.instructions.keys().collect());
                    for index in indices {
                        writeln!(f, "|    {:04} {:?}", index, ssa.instructions[index])?;
                    }
                },
                Branch::Loop(ssa) => {
                    let indices = SortedSet::from_unsorted(ssa.instructions.keys().collect());
                    for index in indices {
                        writeln!(f, "|    {:04} {:?}", index, ssa.instructions[index])?;
                    }
                },
            }
        }
        write!(f, ")")
    }
}
