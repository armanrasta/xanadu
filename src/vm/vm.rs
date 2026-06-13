use crate::vm::chunk::*;
use crate::compiler::OpCode;
use std::collections::HashMap;

/// The Xanadu Virtual Machine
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
    BuiltIn(String),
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
            VMValue::Struct { name, .. } => write!(f, "{} {{...}}", name),
            VMValue::Function(func) => write!(f, "<fn {}>", func.name),
            VMValue::BuiltIn(name) => write!(f, "<builtin {}>", name),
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
        let mut vm = VM {
            stack: Vec::with_capacity(256),
            globals: HashMap::new(),
            output: Vec::new(),
        };
        vm.define_builtins();
        vm
    }

    fn define_builtins(&mut self) {
        self.globals.insert("show".to_string(), VMValue::BuiltIn("show".to_string()));
        self.globals.insert("println".to_string(), VMValue::BuiltIn("println".to_string()));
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

                // FIXED: Use peek() instead of pop().
                // The compiler emits a Pop instruction after DefineGlobal.
                // If we pop here, the stack is empty when the compiler's Pop runs -> Underflow.
                OpCode::DefineGlobal => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    if let Constant::String(name) = &chunk.constants[idx as usize] {
                        let val = self.peek(0)?.clone();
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
                    // For the simplified recursion model, locals are relative to the start of the vector
                    if slot >= self.stack.len() {
                         return Err(self.error(&format!("Local index {} out of bounds (stack len {})", slot, self.stack.len())));
                    }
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
                    let mut items = Vec::new();
                    // Pop in reverse order
                    for _ in 0..count {
                        items.push(self.pop()?);
                    }
                    items.reverse();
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

                OpCode::Closure => {
                    let idx = chunk.read_u16(ip);
                    ip += 2;
                    if let Constant::Function(func) = &chunk.constants[idx as usize] {
                        self.push(VMValue::Function(func.clone()));
                    }
                }

                OpCode::Call => {
                    let arg_count = chunk.code[ip];
                    ip += 1;
                    
                    // Peek at the function (it's below the args)
                    let func_val = self.peek(arg_count as usize)?.clone();
                    
                    // Pop args
                    let mut args = Vec::new();
                    for _ in 0..arg_count {
                        args.push(self.pop()?);
                    }
                    args.reverse();
                    
                    // Pop function
                    self.pop()?; 

                    // Execute Call
                    match func_val {
                        VMValue::BuiltIn(name) => {
                            let res = self.call_builtin(&name, args)?;
                            self.push(res);
                        }
                        VMValue::Function(func_obj) => {
                            // FIXED: Use a sub-VM to handle stack frames simply
                            let mut sub_vm = VM::new();
                            sub_vm.globals = self.globals.clone();
                            
                            // Push args as locals 0, 1, 2...
                            for arg in args {
                                sub_vm.push(arg);
                            }
                            
                            let res = sub_vm.run(&func_obj)?;
                            self.output.extend(sub_vm.output);
                            self.push(res);
                        }
                        _ => return Err(self.error("Not callable")),
                    }
                }

                OpCode::BuildRange => {
                    let inclusive = chunk.code[ip] == 1;
                    ip += 1;
                    let end_val = self.pop()?;
                    let start_val = self.pop()?;
                    
                    match (start_val, end_val) {
                        (VMValue::Int(start), VMValue::Int(end)) => {
                            // Create an iterator object instead of building a massive list
                            // This is crucial for performance (0..1000000 shouldn't allocate 1M ints)
                            let iter = VMIterator::Range { 
                                current: start, 
                                end, 
                                inclusive 
                            };
                            self.push(VMValue::Iterator(Box::new(iter)));
                        }
                        _ => return Err(self.error("Range requires Ints")),
                    }
                }

                OpCode::GetIterator => {
                    let val = self.pop()?;
                    match val {
                        VMValue::List(items) => {
                            let iter = VMIterator::List { items, index: 0 };
                            self.push(VMValue::Iterator(Box::new(iter)));
                        }
                        VMValue::Iterator(_) => {
                            // Already an iterator
                            self.push(val);
                        }
                        _ => return Err(self.error("Value is not iterable")),
                    }
                }

                OpCode::IteratorNext => {
                    let jump_offset = chunk.read_u16(ip);
                    ip += 2;
                    
                    // Peek at iterator (don't pop, we need it for next loop)
                    // In our loop structure, the iterator is at stack[top-1], loop var at top
                    // Wait, let's look at compiler emission:
                    // 1. GetIterator (pushes iterator)
                    // 2. Loop start
                    // 3. IteratorNext (peeks iterator, pushes value or jumps)
                    
                    let iter_idx = self.stack.len() - 2; // Iterator is below the loop var slot (which is nil initially)
                    // Actually, look at compiler:
                    // emit(OpCode::GetIterator);
                    // add_local("__iter__");  <-- Iterator is at stack slot X
                    // emit(OpCode::Nil); 
                    // add_local(name);        <-- Loop var is at stack slot X+1
                    
                    // So the stack top is Loop Var. Below it is Iterator.
                    let iter_val = &mut self.stack[iter_idx];
                    
                    if let VMValue::Iterator(iterator) = iter_val {
                        match iterator.as_mut() {
                            VMIterator::Range { current, end, inclusive } => {
                                let done = if *inclusive { *current > *end } else { *current >= *end };
                                if done {
                                    ip += jump_offset as usize;
                                } else {
                                    let val = VMValue::Int(*current);
                                    *current += 1;
                                    self.push(val);
                                }
                            }
                            VMIterator::List { items, index } => {
                                if *index >= items.len() {
                                    ip += jump_offset as usize;
                                } else {
                                    let val = items[*index].clone();
                                    *index += 1;
                                    self.push(val);
                                }
                            }
                        }
                    } else {
                        return Err(self.error("Expected iterator on stack"));
                    }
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

        // Program finished
        if self.stack.is_empty() {
            Ok(VMValue::Nil)
        } else {
            // Return top of stack if any
            Ok(self.pop()?)
        }
    }

    fn call_builtin(&mut self, name: &str, args: Vec<VMValue>) -> Result<VMValue, VMError> {
        match name {
            "show" => {
                if let Some(val) = args.first() {
                    self.output.push(VMOutput::Visual(val.clone()));
                }
                Ok(VMValue::Nil)
            }
            "println" => {
                let text = args.iter().map(|a| format!("{}", a)).collect::<Vec<_>>().join(" ");
                self.output.push(VMOutput::Text(text));
                Ok(VMValue::Nil)
            }
            _ => Err(self.error(&format!("Unknown builtin {}", name))),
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

    // ── Arithmetic & Comparison ─────────────────────────────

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

    pub fn vm_value_to_value(&self, vm_val: &VMValue) -> crate::interpreter::Value {
        match vm_val {
            VMValue::Int(n) => crate::interpreter::Value::Int(*n),
            VMValue::Float(n) => crate::interpreter::Value::Float(*n),
            VMValue::String(s) => crate::interpreter::Value::String(s.clone()),
            VMValue::Bool(b) => crate::interpreter::Value::Bool(*b),
            VMValue::Nil => crate::interpreter::Value::Nil,
            VMValue::List(items) => {
                crate::interpreter::Value::List(items.iter().map(|i| self.vm_value_to_value(i)).collect())
            }
            VMValue::Map(entries) => {
                crate::interpreter::Value::Map(entries.iter().map(|(k, v)| (self.vm_value_to_value(k), self.vm_value_to_value(v))).collect())
            }
            VMValue::Struct { name, fields } => {
                let mut new_fields = std::collections::HashMap::new();
                for (k, v) in fields {
                    new_fields.insert(k.clone(), self.vm_value_to_value(v));
                }
                crate::interpreter::Value::Struct { name: name.clone(), fields: new_fields }
            }
            VMValue::Function(f) => {
                // This is a bit tricky as VMValue::Function uses FunctionObject but Value::Function uses AST
                // For rendering purposes, we might just need the name
                crate::interpreter::Value::BuiltIn(format!("<fn {}>", f.name))
            }
            VMValue::BuiltIn(name) => crate::interpreter::Value::BuiltIn(name.clone()),
            VMValue::Iterator(_) => crate::interpreter::Value::BuiltIn("<iterator>".to_string()),
        }
    }

    fn error(&self, msg: &str) -> VMError {
        VMError { message: msg.to_string() }
    }
}