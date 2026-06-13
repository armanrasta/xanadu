use crate::compiler::OpCode;
use std::fmt;
use serde::{Serialize, Deserialize};

/// A constant value stored in the chunk's constant pool
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Constant {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,
    Function(FunctionObject),
}

impl fmt::Display for Constant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Constant::Int(n) => write!(f, "{}", n),
            Constant::Float(n) => write!(f, "{}", n),
            Constant::String(s) => write!(f, "\"{}\"", s),
            Constant::Bool(b) => write!(f, "{}", b),
            Constant::Nil => write!(f, "nil"),
            Constant::Function(func) => write!(f, "<fn {}>", func.name),
        }
    }
}

/// A compiled function
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionObject {
    pub name: String,
    pub arity: u8,
    pub chunk: Chunk,
    pub upvalue_count: u8,
}

impl FunctionObject {
    pub fn new(name: String, arity: u8) -> Self {
        FunctionObject {
            name,
            arity,
            chunk: Chunk::new(),
            upvalue_count: 0,
        }
    }
}

/// A chunk of bytecode
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chunk {
    /// Raw bytecode
    pub code: Vec<u8>,
    /// Constant pool
    pub constants: Vec<Constant>,
    /// Line numbers for error reporting (one per byte)
    pub lines: Vec<u32>,
}

impl Chunk {
    pub fn new() -> Self {
        Chunk {
            code: Vec::new(),
            constants: Vec::new(),
            lines: Vec::new(),
        }
    }

    /// Write a single byte
    pub fn write(&mut self, byte: u8, line: u32) {
        self.code.push(byte);
        self.lines.push(line);
    }

    /// Write an opcode
    pub fn write_op(&mut self, op: OpCode, line: u32) {
        self.write(op as u8, line);
    }

    /// Write an opcode with a u16 operand
    pub fn write_op_u16(&mut self, op: OpCode, operand: u16, line: u32) {
        self.write(op as u8, line);
        self.write((operand >> 8) as u8, line);
        self.write(operand as u8, line);
    }

    /// Write an opcode with a u8 operand
    pub fn write_op_u8(&mut self, op: OpCode, operand: u8, line: u32) {
        self.write(op as u8, line);
        self.write(operand, line);
    }

    /// Add a constant and return its index
    pub fn add_constant(&mut self, value: Constant) -> u16 {
        // Check if constant already exists
        for (i, c) in self.constants.iter().enumerate() {
            if c == &value {
                return i as u16;
            }
        }
        self.constants.push(value);
        (self.constants.len() - 1) as u16
    }

    /// Read a u16 from the bytecode at offset
    pub fn read_u16(&self, offset: usize) -> u16 {
        ((self.code[offset] as u16) << 8) | (self.code[offset + 1] as u16)
    }

    /// Get current code length (for jump patching)
    pub fn len(&self) -> usize {
        self.code.len()
    }

    /// Patch a jump instruction's operand
    pub fn patch_jump(&mut self, offset: usize) {
        let jump = self.code.len() - offset - 2;
        if jump > u16::MAX as usize {
            panic!("Jump too large");
        }
        self.code[offset] = (jump >> 8) as u8;
        self.code[offset + 1] = jump as u8;
    }

    /// Disassemble for debugging
    pub fn disassemble(&self, name: &str) {
        println!("== {} ==", name);
        let mut offset = 0;
        while offset < self.code.len() {
            offset = self.disassemble_instruction(offset);
        }
    }

    pub fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);

        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ");
        } else {
            print!("{:4} ", self.lines[offset]);
        }

        let instruction = self.code[offset];
        let op: OpCode = unsafe { std::mem::transmute(instruction) };

        match op {
            // Simple instructions (no operands)
            OpCode::Nil | OpCode::True | OpCode::False | OpCode::Pop |
            OpCode::Add | OpCode::Subtract | OpCode::Multiply | OpCode::Divide |
            OpCode::Modulo | OpCode::Negate | OpCode::Equal | OpCode::NotEqual |
            OpCode::Greater | OpCode::GreaterEqual | OpCode::Less | OpCode::LessEqual |
            OpCode::Not | OpCode::And | OpCode::Or | OpCode::Return |
            OpCode::Index | OpCode::SetIndex | OpCode::Print | OpCode::Show |
            OpCode::GetIterator | OpCode::Throw | OpCode::EndTry |
            OpCode::Dup | OpCode::Swap | OpCode::Halt | OpCode::DefineLocal |
            OpCode::PipeCall => {
                println!("{:?}", op);
                offset + 1
            }

            // u8 operand
            OpCode::Call | OpCode::BuildRange | OpCode::Concat => {
                let operand = self.code[offset + 1];
                println!("{:?} {}", op, operand);
                offset + 2
            }

            // u16 operand
            OpCode::Constant | OpCode::GetLocal | OpCode::SetLocal |
            OpCode::GetGlobal | OpCode::SetGlobal | OpCode::DefineGlobal |
            OpCode::Jump | OpCode::JumpIfFalse | OpCode::JumpIfTrue |
            OpCode::Loop | OpCode::Closure | OpCode::GetField | OpCode::SetField |
            OpCode::BuildList | OpCode::BuildMap | OpCode::IteratorNext |
            OpCode::Import | OpCode::TryCatch => {
                let operand = self.read_u16(offset + 1);
                match op {
                    OpCode::Constant | OpCode::GetGlobal | OpCode::SetGlobal |
                    OpCode::DefineGlobal | OpCode::GetField | OpCode::SetField => {
                        if (operand as usize) < self.constants.len() {
                            println!("{:?} {} ({})", op, operand, self.constants[operand as usize]);
                        } else {
                            println!("{:?} {}", op, operand);
                        }
                    }
                    _ => println!("{:?} {}", op, operand),
                }
                offset + 3
            }

            // u16 + u8 operand
            OpCode::CreateStruct | OpCode::CallMethod => {
                let name_idx = self.read_u16(offset + 1);
                let count = self.code[offset + 3];
                if (name_idx as usize) < self.constants.len() {
                    println!("{:?} {} ({}) count={}", op, name_idx, self.constants[name_idx as usize], count);
                } else {
                    println!("{:?} {} count={}", op, name_idx, count);
                }
                offset + 4
            }
        }
    }
}