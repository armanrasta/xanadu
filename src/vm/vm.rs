use crate::vm::chunk::*;
use crate::compiler::OpCode;
use crate::renderer::TerminalRenderer;
use std::collections::HashMap;

/// The Luma Virtual Machine
pub struct VM {
    /// Value stack
    stack: Vec<VMValue>,
    /// Global variables
    globals: HashMap<String, VMValue>,
    /// Output collector
    pub output: Vec<VMOutput>,
}

/// Runtime value in the VM
#[derive(Debug, Clone)]
pub enum VMValue {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Nil,
    List(Vec<VMValue>),
    Map(Vec<(VMValue, VMValue)>),
    Struct {
        name: String,
        fields: HashMap<String, VMValue>,
    },
    Function(FunctionObject),
    Iterator(Box<VMIterator>),
}

#[derive(Debug, Clone)]
pub enum VMIterator {
    List { items: Vec<VMValue>, index: usize },
    Range { current: i64, end: i64, inclusive: bool },
}

#[derive(Debug, Clone)]
pub enum VMOutput {
    Text(String),
    Visual(VMValue),
}

impl std::fmt::Display for VMValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VMValue::Int(n) => write!(f, "{}", n),
            VMValue::Float(n) => write!(f, "{}", n),
            VMValue::String(s) => write!(f, "{}", s),
            VMValue::Bool(b) => write!(f, "{}", b),
            VMValue::Nil => write!(f, "nil"),
            VMValue::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            VMValue::Struct { name, fields } => write!(f, "{} {{...}}", name),
            VMValue::Function(func) => write!(f, "<fn {}>", func.name),
            _ => write!(f, "{:?}", self),
        }
    }
}

#[derive(Debug)]
pub struct VMError {
    pub message: String,
}

impl VM {
    pub fn new() -> Self {
        VM {
            stack: Vec::with_capacity(256),
            globals: HashMap::new(),
            output: Vec::new(),
        }
    }

    /// Run a compiled function
    pub fn run(&mut self, function: &FunctionObject) -> Result<VMValue, VMError> {
        let chunk = &function.chunk;
        let mut ip = 0; // instruction pointer

        loop {
            if ip >= chunk.code.len() {
                break;
            }

            let op: OpCode = unsafe { std::mem::transmute(chunk.code[ip]) };
            ip += 1;

            match op {
                OpCode::Constant => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    let val = self.constant_to_value(&chunk.constants[idx as usize]);
                    self.push(val);
                }

                OpCode::Nil => self.push(VMValue::Nil),
                OpCode::True => self.push(VMValue::Bool(true)),
                OpCode::False => self.push(VMValue::Bool(false)),

                OpCode::Pop => { self.pop()?; }

                OpCode::Add => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let result = self.add(a, b)?;
                    self.push(result);
                }
                OpCode::Subtract => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let result = self.subtract(a, b)?;
                    self.push(result);
                }
                OpCode::Multiply => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let result = self.multiply(a, b)?;
                    self.push(result);
                }
                OpCode::Divide => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let result = self.divide(a, b)?;
                    self.push(result);
                }
                OpCode::Negate => {
                    let v = self.pop()?;
                    match v {
                        VMValue::Int(n) => self.push(VMValue::Int(-n)),
                        VMValue::Float(n) => self.push(VMValue::Float(-n)),
                        _ => return Err(self.error("Cannot negate non-number")),
                    }
                }

                OpCode::Equal => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.push(VMValue::Bool(self.values_equal(&a, &b)));
                }
                OpCode::NotEqual => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.push(VMValue::Bool(!self.values_equal(&a, &b)));
                }
                OpCode::Less => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.push(VMValue::Bool(self.compare_less(&a, &b)?));
                }
                OpCode::Greater => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.push(VMValue::Bool(self.compare_less(&b, &a)?));
                }
                OpCode::LessEqual => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let less = self.compare_less(&a, &b)?;
                    let eq = self.values_equal(&a, &b);
                    self.push(VMValue::Bool(less || eq));
                }
                OpCode::GreaterEqual => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let less = self.compare_less(&a, &b)?;
                    self.push(VMValue::Bool(!less || self.values_equal(&a, &b)));
                }

                OpCode::Not => {
                    let v = self.pop()?;
                    self.push(VMValue::Bool(!self.is_truthy(&v)));
                }

                OpCode::DefineGlobal => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    if let Constant::String(name) = &chunk.constants[idx as usize] {
                        let val = self.pop()?;
                        self.globals.insert(name.clone(), val);
                    }
                }
                OpCode::GetGlobal => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    if let Constant::String(name) = &chunk.constants[idx as usize] {
                        match self.globals.get(name) {
                            Some(val) => self.push(val.clone()),
                            None => return Err(self.error(&format!("Undefined variable '{}'", name))),
                        }
                    }
                }
                OpCode::SetGlobal => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    if let Constant::String(name) = &chunk.constants[idx as usize] {
                        let val = self.peek(0)?.clone();
                        if self.globals.contains_key(name) {
                            self.globals.insert(name.clone(), val);
                        } else {
                            return Err(self.error(&format!("Undefined variable '{}'", name)));
                        }
                    }
                }

                OpCode::GetLocal => {
                    let slot = chunk.read_u16(ip) as usize;
                    ip += 2;
                    let val = self.stack[slot].clone();
                    self.push(val);
                }
                OpCode::SetLocal => {
                    let slot = chunk.read_u16(ip) as usize;
                    ip += 2;
                    let val = self.peek(0)?.clone();
                    self.stack[slot] = val;
                }

                OpCode::JumpIfFalse => {
                    let offset = chunk.read_u16(ip) as usize;
                    ip += 2;
                    if !self.is_truthy(self.peek(0)?) {
                        ip += offset;
                    }
                }
                OpCode::JumpIfTrue => {
                    let offset = chunk.read_u16(ip) as usize;
                    ip += 2;
                    if self.is_truthy(self.peek(0)?) {
                        ip += offset;
                    }
                }
                OpCode::Jump => {
                    let offset = chunk.read_u16(ip) as usize;
                    ip += 2;
                    ip += offset;
                }
                OpCode::Loop => {
                    let offset = chunk.read_u16(ip) as usize;
                    ip += 2;
                    ip -= offset;
                }

                OpCode::BuildList => {
                    let count = chunk.read_u16(ip) as usize;
                    ip += 2;
                    let start = self.stack.len() - count;
                    let items: Vec<VMValue> = self.stack.drain(start..).collect();
                    self.push(VMValue::List(items));
                }

                OpCode::Print => {
                    let val = self.pop()?;
                    self.output.push(VMOutput::Text(format!("{}", val)));
                }
                OpCode::Show => {
                    let val = self.peek(0)?.clone();
                    self.output.push(VMOutput::Visual(val));
                }

                OpCode::Dup => {
                    let val = self.peek(0)?.clone();
                    self.push(val);
                }

                OpCode::Return => {
                    let result = if self.stack.is_empty() {
                        VMValue::Nil
                    } else {
                        self.pop()?
                    };
                    return Ok(result);
                }

                OpCode::Halt => {
                    break;
                }

                _ => {
                    return Err(self.error(&format!("Unimplemented opcode: {:?}", op)));
                }
            }
        }

        if self.stack.is_empty() {
            Ok(VMValue::Nil)
        } else {
            Ok(self.pop()?)
        }
    }

    // ── Stack Operations ────────────────────────────────────

    fn push(&mut self, value: VMValue) {
        self.stack.push(value);
    }

    fn pop(&mut self) -> Result<VMValue, VMError> {
        self.stack.pop().ok_or_else(|| self.error("Stack underflow"))
    }

    fn peek(&self, distance: usize) -> Result<&VMValue, VMError> {
        let idx = self.stack.len().checked_sub(1 + distance)
            .ok_or_else(|| self.error("Stack underflow"))?;
        Ok(&self.stack[idx])
    }

    // ── Arithmetic ──────────────────────────────────────────

    fn add(&self, a: VMValue, b: VMValue) -> Result<VMValue, VMError> {
        match (&a, &b) {
            (VMValue::Int(x), VMValue::Int(y)) => Ok(VMValue::Int(x + y)),
            (VMValue::Float(x), VMValue::Float(y)) => Ok(VMValue::Float(x + y)),
            (VMValue::Int(x), VMValue::Float(y)) => Ok(VMValue::Float(*x as f64 + y)),
            (VMValue::Float(x), VMValue::Int(y)) => Ok(VMValue::Float(x + *y as f64)),
            (VMValue::String(x), VMValue::String(y)) => Ok(VMValue::String(format!("{}{}", x, y))),
            (VMValue::String(x), b) => Ok(VMValue::String(format!("{}{}", x, b))),
            _ => Err(self.error(&format!("Cannot add {:?} and {:?}", a, b))),
        }
    }

    fn subtract(&self, a: VMValue, b: VMValue) -> Result<VMValue, VMError> {
        match (&a, &b) {
            (VMValue::Int(x), VMValue::Int(y)) => Ok(VMValue::Int(x - y)),
            (VMValue::Float(x), VMValue::Float(y)) => Ok(VMValue::Float(x - y)),
            (VMValue::Int(x), VMValue::Float(y)) => Ok(VMValue::Float(*x as f64 - y)),
            (VMValue::Float(x), VMValue::Int(y)) => Ok(VMValue::Float(x - *y as f64)),
            _ => Err(self.error(&format!("Cannot subtract {:?} and {:?}", a, b))),
        }
    }

    fn multiply(&self, a: VMValue, b: VMValue) -> Result<VMValue, VMError> {
        match (&a, &b) {
            (VMValue::Int(x), VMValue::Int(y)) => Ok(VMValue::Int(x * y)),
            (VMValue::Float(x), VMValue::Float(y)) => Ok(VMValue::Float(x * y)),
            (VMValue::Int(x), VMValue::Float(y)) => Ok(VMValue::Float(*x as f64 * y)),
            (VMValue::Float(x), VMValue::Int(y)) => Ok(VMValue::Float(x * *y as f64)),
            _ => Err(self.error(&format!("Cannot multiply {:?} and {:?}", a, b))),
        }
    }

    fn divide(&self, a: VMValue, b: VMValue) -> Result<VMValue, VMError> {
        match (&a, &b) {
            (_, VMValue::Int(0)) => Err(self.error("Division by zero")),
            (_, VMValue::Float(y)) if *y == 0.0 => Err(self.error("Division by zero")),
            (VMValue::Int(x), VMValue::Int(y)) => Ok(VMValue::Int(x / y)),
            (VMValue::Float(x), VMValue::Float(y)) => Ok(VMValue::Float(x / y)),
            (VMValue::Int(x), VMValue::Float(y)) => Ok(VMValue::Float(*x as f64 / y)),
            (VMValue::Float(x), VMValue::Int(y)) => Ok(VMValue::Float(x / *y as f64)),
            _ => Err(self.error(&format!("Cannot divide {:?} by {:?}", a, b))),
        }
    }

    // ── Helpers ─────────────────────────────────────────────

    fn is_truthy(&self, value: &VMValue) -> bool {
        match value {
            VMValue::Bool(b) => *b,
            VMValue::Nil => false,
            VMValue::Int(0) => false,
            VMValue::Float(f) if *f == 0.0 => false,
            VMValue::String(s) if s.is_empty() => false,
            _ => true,
        }
    }

    fn values_equal(&self, a: &VMValue, b: &VMValue) -> bool {
        match (a, b) {
            (VMValue::Int(x), VMValue::Int(y)) => x == y,
            (VMValue::Float(x), VMValue::Float(y)) => x == y,
            (VMValue::String(x), VMValue::String(y)) => x == y,
            (VMValue::Bool(x), VMValue::Bool(y)) => x == y,
            (VMValue::Nil, VMValue::Nil) => true,
            _ => false,
        }
    }

    fn compare_less(&self, a: &VMValue, b: &VMValue) -> Result<bool, VMError> {
        match (a, b) {
            (VMValue::Int(x), VMValue::Int(y)) => Ok(x < y),
            (VMValue::Float(x), VMValue::Float(y)) => Ok(x < y),
            (VMValue::Int(x), VMValue::Float(y)) => Ok((*x as f64) < *y),
            (VMValue::Float(x), VMValue::Int(y)) => Ok(*x < *y as f64),
            _ => Err(self.error("Cannot compare these types")),
        }
    }

    fn constant_to_value(&self, constant: &Constant) -> VMValue {
        match constant {
            Constant::Int(n) => VMValue::Int(*n),
            Constant::Float(n) => VMValue::Float(*n),
            Constant::String(s) => VMValue::String(s.clone()),
            Constant::Bool(b) => VMValue::Bool(*b),
            Constant::Nil => VMValue::Nil,
            Constant::Function(f) => VMValue::Function(f.clone()),
        }
    }

    fn error(&self, msg: &str) -> VMError {
        VMError { message: msg.to_string() }
    }
}