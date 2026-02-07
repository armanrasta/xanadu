use crate::ast::*;
use super::value::Value;
use super::environment::Environment;

pub struct Interpreter {
    pub env: Environment,
    pub output: Vec<OutputItem>,
}

/// Captures all output from a program
#[derive(Debug, Clone)]
pub enum OutputItem {
    Text(String),
    Visual(Value),
}

type IResult = Result<Value, RuntimeError>;

#[derive(Debug)]
pub struct RuntimeError {
    pub message: String,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Runtime error: {}", self.message)
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            env: Environment::new(),
            output: Vec::new(),
        }
    }

    pub fn run(&mut self, program: &[Expr]) -> IResult {
        let mut last = Value::Nil;

        for expr in program {
            last = self.eval(expr)?;

            // Handle return at top level
            if let Value::ReturnValue(v) = last {
                return Ok(*v);
            }
        }

        Ok(last)
    }

    pub fn eval(&mut self, expr: &Expr) -> IResult {
        match expr {
            // Literals
            Expr::IntLit(n) => Ok(Value::Int(*n)),
            Expr::FloatLit(n) => Ok(Value::Float(*n)),
            Expr::StringLit(s) => Ok(Value::String(self.interpolate_string(s)?)),
            Expr::BoolLit(b) => Ok(Value::Bool(*b)),
            Expr::NilLit => Ok(Value::Nil),

            // Variable
            Expr::Ident(name) => {
                self.env.get(name).cloned().ok_or_else(|| RuntimeError {
                    message: format!("Undefined variable '{}'", name),
                })
            }

            // Binary ops
            Expr::Binary { left, op, right } => {
                let l = self.eval(left)?;
                let r = self.eval(right)?;
                self.eval_binary(l, *op, r)
            }

            // Unary ops
            Expr::Unary { op, operand } => {
                let val = self.eval(operand)?;
                self.eval_unary(*op, val)
            }

            // Let / Var binding
            Expr::Let { name, mutable, value, .. } => {
                let val = self.eval(value)?;
                self.env.define(name.clone(), val.clone(), *mutable);
                Ok(val)
            }

            // Assignment
            Expr::Assign { name, value } => {
                let val = self.eval(value)?;
                self.env.set(name, val.clone()).map_err(|msg| RuntimeError { message: msg })?;
                Ok(val)
            }

            // Compound assignment
            Expr::AssignOp { name, op, value } => {
                let current = self.env.get(name).cloned().ok_or_else(|| RuntimeError {
                    message: format!("Undefined variable '{}'", name),
                })?;
                let rhs = self.eval(value)?;
                let result = self.eval_binary(current, *op, rhs)?;
                self.env.set(name, result.clone()).map_err(|msg| RuntimeError { message: msg })?;
                Ok(result)
            }

            // Block
            Expr::Block(stmts) => {
                self.env.push_scope();
                let mut last = Value::Nil;

                for stmt in stmts {
                    last = self.eval(stmt)?;
                    if matches!(last, Value::ReturnValue(_) | Value::BreakValue | Value::ContinueValue) {
                        break;
                    }
                }

                self.env.pop_scope();
                Ok(last)
            }

            // If expression
            Expr::If { condition, then_branch, else_branch } => {
                let cond = self.eval(condition)?;
                if cond.is_truthy() {
                    self.eval(then_branch)
                } else if let Some(else_b) = else_branch {
                    self.eval(else_b)
                } else {
                    Ok(Value::Nil)
                }
            }

            // While loop
            Expr::While { condition, body } => {
                loop {
                    let cond = self.eval(condition)?;
                    if !cond.is_truthy() {
                        break;
                    }
                    let result = self.eval(body)?;
                    match result {
                        Value::BreakValue => break,
                        Value::ContinueValue => continue,
                        Value::ReturnValue(_) => return Ok(result),
                        _ => {}
                    }
                }
                Ok(Value::Nil)
            }

            // For loop
            Expr::For { name, iterable, body } => {
                let iter_val = self.eval(iterable)?;
                let items = self.to_iterable(iter_val)?;

                self.env.push_scope();
                self.env.define(name.clone(), Value::Nil, true);

                for item in items {
                    self.env.set(name, item).ok();
                    let result = self.eval(body)?;
                    match result {
                        Value::BreakValue => break,
                        Value::ContinueValue => continue,
                        Value::ReturnValue(_) => {
                            self.env.pop_scope();
                            return Ok(result);
                        }
                        _ => {}
                    }
                }

                self.env.pop_scope();
                Ok(Value::Nil)
            }

            // Function definition
            Expr::FnDef { name, params, body, .. } => {
                let func = Value::Function {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                };
                self.env.define(name.clone(), func.clone(), false);
                Ok(func)
            }

            // Function call
            Expr::Call { callee, args } => {
                let func = self.eval(callee)?;
                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval(arg)?);
                }
                self.call_function(func, eval_args)
            }

            // Method call
            Expr::MethodCall { object, method, args } => {
                let obj = self.eval(object)?;
                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval(arg)?);
                }
                self.call_method(obj, method, eval_args)
            }

            // Field access
            Expr::Field { object, name } => {
                let obj = self.eval(object)?;
                match obj {
                    Value::Struct { fields, .. } => {
                        fields.get(name).cloned().ok_or_else(|| RuntimeError {
                            message: format!("Unknown field '{}'", name),
                        })
                    }
                    _ => Err(RuntimeError {
                        message: format!("Cannot access field '{}' on {}", name, obj.type_name()),
                    }),
                }
            }

            // Index
            Expr::Index { object, index } => {
                let obj = self.eval(object)?;
                let idx = self.eval(index)?;
                self.eval_index(obj, idx)
            }

            // Return
            Expr::Return(value) => {
                let val = match value {
                    Some(v) => self.eval(v)?,
                    None => Value::Nil,
                };
                Ok(Value::ReturnValue(Box::new(val)))
            }

            Expr::Break => Ok(Value::BreakValue),
            Expr::Continue => Ok(Value::ContinueValue),

            // List literal
            Expr::List(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval(item)?);
                }
                Ok(Value::List(values))
            }

            // Range
            Expr::Range { start, end, inclusive } => {
                let s = self.eval(start)?;
                let e = self.eval(end)?;
                match (&s, &e) {
                    (Value::Int(a), Value::Int(b)) => {
                        let range: Vec<Value> = if *inclusive {
                            (*a..=*b).map(Value::Int).collect()
                        } else {
                            (*a..*b).map(Value::Int).collect()
                        };
                        Ok(Value::List(range))
                    }
                    _ => Err(RuntimeError {
                        message: "Range requires Int values".to_string(),
                    }),
                }
            }

            // Pipeline
            Expr::Pipeline { value, func } => {
                let val = self.eval(value)?;
                let f = self.eval(func)?;
                self.call_function(f, vec![val])
            }

            // Lambda
            Expr::Lambda { params, body } => {
                Ok(Value::Lambda {
                    params: params.clone(),
                    body: body.clone(),
                })
            }

            // Struct definition
            Expr::StructDef { name, .. } => {
                // Store struct type info (simplified for now)
                Ok(Value::String(format!("<struct {}>", name)))
            }

            // Struct literal
            Expr::StructLit { name, fields } => {
                let mut field_map = std::collections::HashMap::new();
                for (fname, fexpr) in fields {
                    field_map.insert(fname.clone(), self.eval(fexpr)?);
                }
                Ok(Value::Struct {
                    name: name.clone(),
                    fields: field_map,
                })
            }

            // Match
            Expr::Match { subject, arms } => {
                let val = self.eval(subject)?;
                for arm in arms {
                    if self.pattern_matches(&arm.pattern, &val) {
                        self.env.push_scope();
                        self.bind_pattern(&arm.pattern, &val);
                        let result = self.eval(&arm.body)?;
                        self.env.pop_scope();
                        return Ok(result);
                    }
                }
                Err(RuntimeError {
                    message: "No matching pattern".to_string(),
                })
            }

            Expr::Show(expr) => {
                let val = self.eval(expr)?;
                self.output.push(OutputItem::Visual(val.clone()));
                Ok(val)
            }

            Expr::Println(expr) => {
                let val = self.eval(expr)?;
                self.output.push(OutputItem::Text(format!("{}", val)));
                Ok(Value::Nil)
            }

            Expr::MapLit(_) => {
                // TODO: implement map literals
                Ok(Value::Nil)
            }
        }
    }

    // ── Binary operations ───────────────────────────────────

    fn eval_binary(&self, left: Value, op: BinOp, right: Value) -> IResult {
        match op {
            BinOp::Add => self.add(left, right),
            BinOp::Sub => self.sub(left, right),
            BinOp::Mul => self.mul(left, right),
            BinOp::Div => self.div(left, right),
            BinOp::Mod => self.modulo(left, right),
            BinOp::Eq => Ok(Value::Bool(left == right)),
            BinOp::Ne => Ok(Value::Bool(left != right)),
            BinOp::Lt => self.compare(left, right, |a, b| a < b),
            BinOp::Gt => self.compare(left, right, |a, b| a > b),
            BinOp::Le => self.compare(left, right, |a, b| a <= b),
            BinOp::Ge => self.compare(left, right, |a, b| a >= b),
            BinOp::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
            BinOp::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
        }
    }

    fn add(&self, l: Value, r: Value) -> IResult {
        match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 + b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + *b as f64)),
            (Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (Value::String(a), b) => Ok(Value::String(format!("{}{}", a, b))),
            (Value::List(a), Value::List(b)) => {
                let mut result = a.clone();
                result.extend(b.clone());
                Ok(Value::List(result))
            }
            _ => Err(RuntimeError {
                message: format!("Cannot add {} and {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn sub(&self, l: Value, r: Value) -> IResult {
        match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 - b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - *b as f64)),
            _ => Err(RuntimeError {
                message: format!("Cannot subtract {} and {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn mul(&self, l: Value, r: Value) -> IResult {
        match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 * b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * *b as f64)),
            (Value::String(s), Value::Int(n)) => Ok(Value::String(s.repeat(*n as usize))),
            _ => Err(RuntimeError {
                message: format!("Cannot multiply {} and {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn div(&self, l: Value, r: Value) -> IResult {
        match (&l, &r) {
            (_, Value::Int(0)) => Err(RuntimeError { message: "Division by zero".to_string() }),
            (_, Value::Float(f)) if *f == 0.0 => Err(RuntimeError { message: "Division by zero".to_string() }),
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a / b)),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a / b)),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Float(*a as f64 / b)),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a / *b as f64)),
            _ => Err(RuntimeError {
                message: format!("Cannot divide {} by {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn modulo(&self, l: Value, r: Value) -> IResult {
        match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a % b)),
            _ => Err(RuntimeError {
                message: format!("Cannot modulo {} and {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn compare<F: Fn(f64, f64) -> bool>(&self, l: Value, r: Value, cmp: F) -> IResult {
        match (&l, &r) {
            (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(cmp(*a as f64, *b as f64))),
            (Value::Float(a), Value::Float(b)) => Ok(Value::Bool(cmp(*a, *b))),
            (Value::Int(a), Value::Float(b)) => Ok(Value::Bool(cmp(*a as f64, *b))),
            (Value::Float(a), Value::Int(b)) => Ok(Value::Bool(cmp(*a, *b as f64))),
            (Value::String(a), Value::String(b)) => Ok(Value::Bool(cmp(a.len() as f64, b.len() as f64))),
            _ => Err(RuntimeError {
                message: format!("Cannot compare {} and {}", l.type_name(), r.type_name()),
            }),
        }
    }

    fn eval_unary(&self, op: UnOp, val: Value) -> IResult {
        match op {
            UnOp::Neg => match val {
                Value::Int(n) => Ok(Value::Int(-n)),
                Value::Float(n) => Ok(Value::Float(-n)),
                _ => Err(RuntimeError {
                    message: format!("Cannot negate {}", val.type_name()),
                }),
            },
            UnOp::Not => Ok(Value::Bool(!val.is_truthy())),
        }
    }

    // ── Function calls ──────────────────────────────────────

    fn call_function(&mut self, func: Value, args: Vec<Value>) -> IResult {
        match func {
            Value::Function { params, body, .. } => {
                self.env.push_scope();
                for (i, param) in params.iter().enumerate() {
                    let val = args.get(i).cloned()
                        .or_else(|| param.default.as_ref().and_then(|d| self.eval(d).ok()))
                        .unwrap_or(Value::Nil);
                    self.env.define(param.name.clone(), val, false);
                }
                let result = self.eval(&body)?;
                self.env.pop_scope();

                match result {
                    Value::ReturnValue(v) => Ok(*v),
                    other => Ok(other),
                }
            }
            Value::Lambda { params, body } => {
                self.env.push_scope();
                for (i, param) in params.iter().enumerate() {
                    let val = args.get(i).cloned().unwrap_or(Value::Nil);
                    self.env.define(param.name.clone(), val, false);
                }
                let result = self.eval(&body)?;
                self.env.pop_scope();

                match result {
                    Value::ReturnValue(v) => Ok(*v),
                    other => Ok(other),
                }
            }
            Value::BuiltIn(name) => self.call_builtin(&name, args),
            _ => Err(RuntimeError {
                message: format!("'{}' is not callable", func.type_name()),
            }),
        }
    }

    fn call_builtin(&mut self, name: &str, args: Vec<Value>) -> IResult {
        match name {
            "println" => {
                let text = args.iter().map(|a| format!("{}", a)).collect::<Vec<_>>().join(" ");
                self.output.push(OutputItem::Text(text));
                Ok(Value::Nil)
            }
            "print" => {
                let text = args.iter().map(|a| format!("{}", a)).collect::<Vec<_>>().join(" ");
                self.output.push(OutputItem::Text(text));
                Ok(Value::Nil)
            }
            "show" => {
                if let Some(val) = args.into_iter().next() {
                    self.output.push(OutputItem::Visual(val.clone()));
                    Ok(val)
                } else {
                    Ok(Value::Nil)
                }
            }
            "len" => {
                match args.first() {
                    Some(Value::List(l)) => Ok(Value::Int(l.len() as i64)),
                    Some(Value::String(s)) => Ok(Value::Int(s.len() as i64)),
                    Some(Value::Map(m)) => Ok(Value::Int(m.len() as i64)),
                    _ => Err(RuntimeError { message: "len() requires a list, string, or map".to_string() }),
                }
            }
            "type_of" => {
                match args.first() {
                    Some(v) => Ok(Value::String(v.type_name().to_string())),
                    None => Ok(Value::String("Nil".to_string())),
                }
            }
            "to_string" => {
                match args.first() {
                    Some(v) => Ok(Value::String(format!("{}", v))),
                    None => Ok(Value::String(String::new())),
                }
            }
            "to_int" => {
                match args.first() {
                    Some(Value::Float(f)) => Ok(Value::Int(*f as i64)),
                    Some(Value::String(s)) => {
                        s.parse::<i64>()
                            .map(Value::Int)
                            .map_err(|_| RuntimeError { message: format!("Cannot convert '{}' to Int", s) })
                    }
                    Some(Value::Bool(b)) => Ok(Value::Int(if *b { 1 } else { 0 })),
                    _ => Err(RuntimeError { message: "Cannot convert to Int".to_string() }),
                }
            }
            "to_float" => {
                match args.first() {
                    Some(Value::Int(n)) => Ok(Value::Float(*n as f64)),
                    Some(Value::String(s)) => {
                        s.parse::<f64>()
                            .map(Value::Float)
                            .map_err(|_| RuntimeError { message: format!("Cannot convert '{}' to Float", s) })
                    }
                    _ => Err(RuntimeError { message: "Cannot convert to Float".to_string() }),
                }
            }
            "abs" => {
                match args.first() {
                    Some(Value::Int(n)) => Ok(Value::Int(n.abs())),
                    Some(Value::Float(n)) => Ok(Value::Float(n.abs())),
                    _ => Err(RuntimeError { message: "abs() requires a number".to_string() }),
                }
            }
            "sqrt" => {
                match args.first() {
                    Some(Value::Int(n)) => Ok(Value::Float((*n as f64).sqrt())),
                    Some(Value::Float(n)) => Ok(Value::Float(n.sqrt())),
                    _ => Err(RuntimeError { message: "sqrt() requires a number".to_string() }),
                }
            }
            "push" => {
                // push(list, item) - returns new list
                if args.len() >= 2 {
                    if let Value::List(mut l) = args[0].clone() {
                        l.push(args[1].clone());
                        Ok(Value::List(l))
                    } else {
                        Err(RuntimeError { message: "push() requires a list".to_string() })
                    }
                } else {
                    Err(RuntimeError { message: "push() requires 2 arguments".to_string() })
                }
            }
            "sum" => {
                match args.first() {
                    Some(Value::List(l)) => {
                        let mut total = 0i64;
                        for item in l {
                            match item {
                                Value::Int(n) => total += n,
                                _ => return Err(RuntimeError { message: "sum() requires list of numbers".to_string() }),
                            }
                        }
                        Ok(Value::Int(total))
                    }
                    _ => Err(RuntimeError { message: "sum() requires a list".to_string() }),
                }
            }
            _ => Err(RuntimeError {
                message: format!("Unknown builtin function: {}", name),
            }),
        }
    }

    fn call_method(&mut self, obj: Value, method: &str, args: Vec<Value>) -> IResult {
        match (&obj, method) {
            (Value::List(list), "len") => Ok(Value::Int(list.len() as i64)),
            (Value::List(list), "push") => {
                let mut new_list = list.clone();
                for arg in args {
                    new_list.push(arg);
                }
                Ok(Value::List(new_list))
            }
            (Value::List(list), "pop") => {
                let mut new_list = list.clone();
                let popped = new_list.pop().unwrap_or(Value::Nil);
                Ok(popped)
            }
            (Value::List(list), "map") => {
                if let Some(func) = args.into_iter().next() {
                    let mut result = Vec::new();
                    for item in list {
                        result.push(self.call_function(func.clone(), vec![item.clone()])?);
                    }
                    Ok(Value::List(result))
                } else {
                    Err(RuntimeError { message: "map() requires a function argument".to_string() })
                }
            }
            (Value::List(list), "filter") => {
                if let Some(func) = args.into_iter().next() {
                    let mut result = Vec::new();
                    for item in list {
                        let keep = self.call_function(func.clone(), vec![item.clone()])?;
                        if keep.is_truthy() {
                            result.push(item.clone());
                        }
                    }
                    Ok(Value::List(result))
                } else {
                    Err(RuntimeError { message: "filter() requires a function argument".to_string() })
                }
            }
            (Value::List(list), "sum") => {
                let mut total = 0.0f64;
                for item in list {
                    match item {
                        Value::Int(n) => total += *n as f64,
                        Value::Float(n) => total += n,
                        _ => return Err(RuntimeError { message: "sum() requires numeric list".to_string() }),
                    }
                }
                if total.fract() == 0.0 {
                    Ok(Value::Int(total as i64))
                } else {
                    Ok(Value::Float(total))
                }
            }
            (Value::List(list), "contains") => {
                if let Some(target) = args.first() {
                    Ok(Value::Bool(list.contains(target)))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            (Value::List(list), "reversed") => {
                let mut rev = list.clone();
                rev.reverse();
                Ok(Value::List(rev))
            }
            (Value::List(list), "sorted") => {
                let mut sorted = list.clone();
                sorted.sort_by(|a, b| {
                    match (a, b) {
                        (Value::Int(x), Value::Int(y)) => x.cmp(y),
                        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
                        (Value::String(x), Value::String(y)) => x.cmp(y),
                        _ => std::cmp::Ordering::Equal,
                    }
                });
                Ok(Value::List(sorted))
            }
            (Value::String(s), "len") => Ok(Value::Int(s.len() as i64)),
            (Value::String(s), "to_upper") => Ok(Value::String(s.to_uppercase())),
            (Value::String(s), "to_lower") => Ok(Value::String(s.to_lowercase())),
            (Value::String(s), "trim") => Ok(Value::String(s.trim().to_string())),
            (Value::String(s), "split") => {
                let sep = match args.first() {
                    Some(Value::String(sep)) => sep.as_str(),
                    _ => " ",
                };
                Ok(Value::List(s.split(sep).map(|p| Value::String(p.to_string())).collect()))
            }
            (Value::String(s), "contains") => {
                if let Some(Value::String(sub)) = args.first() {
                    Ok(Value::Bool(s.contains(sub.as_str())))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            (Value::String(s), "starts_with") => {
                if let Some(Value::String(prefix)) = args.first() {
                    Ok(Value::Bool(s.starts_with(prefix.as_str())))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            (Value::String(s), "replace") => {
                if args.len() >= 2 {
                    if let (Value::String(from), Value::String(to)) = (&args[0], &args[1]) {
                        Ok(Value::String(s.replace(from.as_str(), to.as_str())))
                    } else {
                        Err(RuntimeError { message: "replace() requires string arguments".to_string() })
                    }
                } else {
                    Err(RuntimeError { message: "replace() requires 2 arguments".to_string() })
                }
            }
            (Value::String(s), "is_empty") => Ok(Value::Bool(s.is_empty())),
            _ => Err(RuntimeError {
                message: format!("Unknown method '{}' on {}", method, obj.type_name()),
            }),
        }
    }

    // ── Helpers ──────────────────────────────────────────────

    fn eval_index(&self, obj: Value, idx: Value) -> IResult {
        match (&obj, &idx) {
            (Value::List(list), Value::Int(i)) => {
                let index = if *i < 0 {
                    (list.len() as i64 + i) as usize
                } else {
                    *i as usize
                };
                list.get(index).cloned().ok_or_else(|| RuntimeError {
                    message: format!("Index {} out of bounds (len {})", i, list.len()),
                })
            }
            (Value::String(s), Value::Int(i)) => {
                let index = if *i < 0 {
                    (s.len() as i64 + i) as usize
                } else {
                    *i as usize
                };
                s.chars().nth(index)
                    .map(|c| Value::String(c.to_string()))
                    .ok_or_else(|| RuntimeError {
                        message: format!("Index {} out of bounds", i),
                    })
            }
            _ => Err(RuntimeError {
                message: format!("Cannot index {} with {}", obj.type_name(), idx.type_name()),
            }),
        }
    }

    fn to_iterable(&self, val: Value) -> Result<Vec<Value>, RuntimeError> {
        match val {
            Value::List(items) => Ok(items),
            Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
            _ => Err(RuntimeError {
                message: format!("Cannot iterate over {}", val.type_name()),
            }),
        }
    }

    fn pattern_matches(&self, pattern: &Pattern, value: &Value) -> bool {
        match pattern {
            Pattern::Wildcard => true,
            Pattern::Literal(lit_expr) => {
                // Compare literal pattern to value
                match (lit_expr, value) {
                    (Expr::IntLit(a), Value::Int(b)) => a == b,
                    (Expr::FloatLit(a), Value::Float(b)) => a == b,
                    (Expr::StringLit(a), Value::String(b)) => a == b,
                    (Expr::BoolLit(a), Value::Bool(b)) => a == b,
                    (Expr::NilLit, Value::Nil) => true,
                    _ => false,
                }
            }
            Pattern::Ident(_) => true, // Always matches, binds value
            Pattern::Range { .. } => {
                // TODO: range pattern matching
                false
            }
        }
    }

    fn bind_pattern(&mut self, pattern: &Pattern, value: &Value) {
        if let Pattern::Ident(name) = pattern {
            self.env.define(name.clone(), value.clone(), false);
        }
    }

    fn interpolate_string(&self, s: &str) -> Result<String, RuntimeError> {
        let mut result = String::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            if chars[i] == '{' && i + 1 < chars.len() && chars[i + 1] != '{' {
                // Find matching }
                let start = i + 1;
                let mut depth = 1;
                i += 1;
                while i < chars.len() && depth > 0 {
                    if chars[i] == '{' { depth += 1; }
                    if chars[i] == '}' { depth -= 1; }
                    if depth > 0 { i += 1; }
                }
                let expr_str: String = chars[start..i].iter().collect();
                
                // Try to look up as variable name
                if let Some(val) = self.env.get(&expr_str) {
                    result.push_str(&format!("{}", val));
                } else {
                    result.push('{');
                    result.push_str(&expr_str);
                    result.push('}');
                }
                i += 1; // skip closing }
            } else {
                result.push(chars[i]);
                i += 1;
            }
        }

        Ok(result)
    }
}