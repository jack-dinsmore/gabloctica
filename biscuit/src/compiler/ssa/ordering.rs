use std::{ops::{Deref, DerefMut}, slice::Iter};

use rustc_hash::FxHashMap;

use crate::{bytecode::VariableType, compiler::{Function, ssa::{Instruction, Location, ThetaIdentifier, ssa_data::SsaData}}, parser::SyntaxNode};


#[derive(Clone)]
pub(crate) enum Ssa {
    Unordered { data: SsaData, },
    Ordered { data: SsaData, instruction_order: Vec<u32>, last_used: FxHashMap<u32, u32> }
}

impl Ssa {
    pub fn new(node: &SyntaxNode, arguments: &FxHashMap<String, VariableType>, available_functions: &FxHashMap<String, Function>, return_type: VariableType) -> Result<Self, String> {
        Ok(Ssa::Unordered{data: SsaData::new(node, arguments, available_functions, return_type)?})
    }

    /// Get the instruction order of this branch and return those used by previous tiers (if there are any)
    pub fn order(&mut self, desired_variables: &[ThetaIdentifier]) -> Vec<Location> {
        let mut last_used = FxHashMap::default(); // Line K was last used by line V
        for v in desired_variables {
            match v {
                ThetaIdentifier::Declared(_, _, branch_loc) => {last_used.insert(*branch_loc, u32::MAX);},
                ThetaIdentifier::Action => (),
            };
        }

        // Find where the branches were first used
        let mut first_use_of_branch = FxHashMap::default();
        let mut branches_used = FxHashMap::default();
        for instruction_index in 0..self.instructions.len() as u32 {
            if let Instruction::Theta(b, _) = self.instructions[&instruction_index] {
                if !first_use_of_branch.contains_key(&b) {
                    first_use_of_branch.insert(b, instruction_index);
                    branches_used.insert(b, Vec::new());
                }
            }
        }

        // Proceed backwards and check if each instruction is used
        let mut reverse_instruction_order = Vec::new();
        for instruction_index in (0..self.instructions.len() as u32).rev() {
            let instruction = self.instructions[&instruction_index].clone();
            if !last_used.contains_key(&Location::local(instruction_index)) && !instruction.is_action() { continue; } // The instruction is not used

            // Include the instruction
            reverse_instruction_order.push(instruction_index);

            // Mark its dependencies as used
            let dependencies = match instruction {
                Instruction::Theta(b, variable) => {
                    branches_used.get_mut(&b).unwrap().push(variable);

                    // Order the loop
                    if first_use_of_branch[&b] == instruction_index {
                        match &mut self.branches[b as usize] {
                            super::Branch::If(condition, ssa) => {
                                let mut output = ssa.order(&branches_used[&b]);
                                output.push(*condition);
                                output
                            }
                            super::Branch::Loop(ssa) => {
                                ssa.order(&branches_used[&b])
                            },
                        }
                    } else {
                        Vec::new()
                    }
                },
                _ => instruction.get_var_dependencies()
            };
            for var in dependencies {
                if !last_used.contains_key(&var) {
                    last_used.insert(var, instruction_index);
                }
            }
        }

        // Set the instruction order
        reverse_instruction_order.reverse();
        let instruction_order = reverse_instruction_order;
        let data = match self {
            Self::Ordered { data, .. } => data,
            Self::Unordered { data, .. } => data,
        };

        // Determine which external variables this code used
        let mut external_locations = Vec::new();
        let mut local_last_used = FxHashMap::default();
        for (k, v) in last_used {
            if k.is_local() {
                local_last_used.insert(k.index, v);
            } else {
                external_locations.push(k.demote())
            }
        }

        *self = Self::Ordered { data: data.clone(), instruction_order, last_used: local_last_used };
        external_locations
    }

    pub fn iter<'a>(&'a self) -> InstructionIterator<'a> {
        match self {
            Self::Ordered { data, instruction_order, .. } => {
                InstructionIterator {
                    instructions: &data.instructions,
                    instruction_index_iterator: instruction_order.iter()
                }
            },
            _ => panic!("Called iter on an unordered Ssa")
        }
    }
}

impl Deref for Ssa {
    type Target = SsaData;

    fn deref(&self) -> &Self::Target {
        match self {
            Ssa::Unordered { data } => data,
            Ssa::Ordered { data, .. } => data,
        }
    }
}

impl DerefMut for Ssa {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Ssa::Unordered { data } => data,
            Ssa::Ordered { data, .. } => data,
        }
    }
}


pub(crate) struct InstructionIterator<'a> {
    instructions: &'a FxHashMap<u32, Instruction>,
    instruction_index_iterator: Iter<'a, u32>
}
impl<'a> Iterator for InstructionIterator<'a> {
    type Item = (u32, &'a Instruction);

    fn next(&mut self) -> Option<Self::Item> {
        match self.instruction_index_iterator.next() {
            Some(i) => Some((*i, &self.instructions[i])),
            None => None
        }
    }
}
impl std::fmt::Debug for Ssa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Ssa::Unordered { data } => write!(f, "{:?}", data),
            Ssa::Ordered { data, .. } => write!(f, "{:?}", data),
        }
        
    }
}
