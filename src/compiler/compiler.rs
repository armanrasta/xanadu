use crate::ast::*;
use crate::vm::chunk::*;
use super::opcode::OpCode;

/// Compiles AST into bytecode
pub struct Compiler {
    /// Current function being compiled
    function: FunctionObject,
    /// Local variable tracking
    locals: Vec<Local>,
    /// Current scope depth
    scope_depth: u32,
    /// Current line for error reporting
    current_line: u32,
}

#[derive(Debug, Clone)]
struct Local {
    name: String,
    depth: u32,
    _mutable: bool,
    _initialized: bool,
}

#[derive(Debug)]
pub struct CompileError {
    pub message: String,
    pub line: u32,
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Compile error at line {}: {}", self.line, self.message)
    }
}

type CResult<T> = Result<T, CompileError>;

impl Compiler {
    pub fn new() -> Self {
        Compiler {
            function: FunctionObject::new("__main__".to_string(), 0),
            locals: Vec::new(),
            scope_depth: 0,
            current_line: 1,
        }
    }

    /// Compile a program (list of expressions/statements)
    pub fn compile(mut self, program: &[Expr]) -> CResult<FunctionObject> {
        for expr in program {
            self.compile_expr(expr)?;
            // Pop the result of expression statements
            // (except the last one which is the program's return value)
            self.emit(OpCode::Pop);
        }
        // Remove last Pop, replace with Return
        if !self.function.chunk.code.is_empty() {
            self.function.chunk.code.pop();
            self.function.chunk.lines.pop();
        }
        self.emit(OpCode::Return);
        Ok(self.function)
    }

    /// Compile a single expression/statement
    fn compile_expr(&mut self, expr: &Expr) -> CResult<()> {
        match expr {
            // ── Literals ────────────────────────────────────
            Expr::IntLit(n) => {
                let idx = self.add_constant(Constant::Int(*n));
                self.emit_u16(OpCode::Constant, idx);
            }
            Expr::FloatLit(n) => {
                let idx = self.add_constant(Constant::Float(*n));
                self.emit_u16(OpCode::Constant, idx);
            }
            Expr::StringLit(s) => {
                self.compile_interpolated_string(s)?;
            }
            Expr::BoolLit(true) => self.emit(OpCode::True),
            Expr::BoolLit(false) => self.emit(OpCode::False),
            Expr::NilLit => self.emit(OpCode::Nil),

            // ── Variables ───────────────────────────────────
            Expr::Ident(name) => {
                self.compile_variable_get(name)?;
            }

            Expr::Let { name, mutable, value, .. } => {
                self.compile_expr(value)?;
                if self.scope_depth > 0 {
                    self.add_local(name.clone(), *mutable);
                } else {
                    let idx = self.add_constant(Constant::String(name.clone()));
                    self.emit_u16(OpCode::DefineGlobal, idx);
                }
            }

            Expr::Assign { name, value } => {
                self.compile_expr(value)?;
                self.compile_variable_set(name)?;
            }

            Expr::AssignOp { name, op, value } => {
                self.compile_variable_get(name)?;
                self.compile_expr(value)?;
                self.compile_binary_op(op)?;
                self.compile_variable_set(name)?;
            }

            // ── Binary Operations ───────────────────────────
            Expr::Binary { left, op, right } => {
                self.compile_expr(left)?;
                self.compile_expr(right)?;
                self.compile_binary_op(op)?;
            }

            // ── Unary Operations ────────────────────────────
            Expr::Unary { op, operand } => {
                self.compile_expr(operand)?;
                match op {
                    UnOp::Neg => self.emit(OpCode::Negate),
                    UnOp::Not => self.emit(OpCode::Not),
                }
            }

            // ── Block ───────────────────────────────────────
            Expr::Block(stmts) => {
                self.begin_scope();
                for (i, stmt) in stmts.iter().enumerate() {
                    self.compile_expr(stmt)?;
                    // Pop intermediate values, keep last
                    if i < stmts.len() - 1 {
                        self.emit(OpCode::Pop);
                    }
                }
                if stmts.is_empty() {
                    self.emit(OpCode::Nil);
                }
                self.end_scope();
            }

            // ── If Expression ───────────────────────────────
            Expr::If { condition, then_branch, else_branch } => {
                self.compile_expr(condition)?;

                // Jump to else if false
                let else_jump = self.emit_jump(OpCode::JumpIfFalse);
                self.emit(OpCode::Pop); // pop condition

                self.compile_expr(then_branch)?;

                let end_jump = self.emit_jump(OpCode::Jump);

                self.patch_jump(else_jump);
                self.emit(OpCode::Pop); // pop condition

                if let Some(else_b) = else_branch {
                    self.compile_expr(else_b)?;
                } else {
                    self.emit(OpCode::Nil);
                }

                self.patch_jump(end_jump);
            }

            // ── While Loop ──────────────────────────────────
            Expr::While { condition, body } => {
                let loop_start = self.function.chunk.len();

                self.compile_expr(condition)?;
                let exit_jump = self.emit_jump(OpCode::JumpIfFalse);
                self.emit(OpCode::Pop); // pop condition

                self.compile_expr(body)?;
                self.emit(OpCode::Pop); // pop body result

                self.emit_loop(loop_start);

                self.patch_jump(exit_jump);
                self.emit(OpCode::Pop); // pop condition
                self.emit(OpCode::Nil); // while returns nil
            }

            // ── For Loop ────────────────────────────────────
            Expr::For { name, iterable, body } => {
                self.begin_scope();

                // Evaluate iterable and get iterator
                self.compile_expr(iterable)?;
                self.emit(OpCode::GetIterator);
                let _iter_slot = self.locals.len();
                self.add_local("__iter__".to_string(), false);

                // Loop variable
                self.emit(OpCode::Nil);
                self.add_local(name.clone(), true);
                let var_slot = self.locals.len() - 1;

                let loop_start = self.function.chunk.len();

                // Get next value from iterator
                let exit_jump = self.emit_jump(OpCode::IteratorNext);

                // Store in loop variable
                self.emit_u16(OpCode::SetLocal, var_slot as u16);
                self.emit(OpCode::Pop);

                // Body
                self.compile_expr(body)?;
                self.emit(OpCode::Pop); // pop body result

                self.emit_loop(loop_start);

                self.patch_jump(exit_jump);
                self.end_scope();
                self.emit(OpCode::Nil); // for returns nil
            }

            // ── Function Definition ─────────────────────────
            Expr::FnDef { name, params, body, .. } => {
                let func = self.compile_function(name, params, body)?;
                let idx = self.add_constant(Constant::Function(func));
                self.emit_u16(OpCode::Closure, idx);

                if self.scope_depth > 0 {
                    self.add_local(name.clone(), false);
                } else {
                    let name_idx = self.add_constant(Constant::String(name.clone()));
                    self.emit_u16(OpCode::DefineGlobal, name_idx);
                }
            }

            // ── Function Call ───────────────────────────────
            Expr::Call { callee, args } => {
                self.compile_expr(callee)?;
                let arg_count = args.len() as u8;
                for arg in args {
                    self.compile_expr(arg)?;
                }
                self.emit_u8(OpCode::Call, arg_count);
            }

            // ── Method Call ─────────────────────────────────
            Expr::MethodCall { object, method, args } => {
                self.compile_expr(object)?;
                for arg in args {
                    self.compile_expr(arg)?;
                }
                let name_idx = self.add_constant(Constant::String(method.clone()));
                self.emit_u16(OpCode::CallMethod, name_idx);
                // Write arg count as extra byte
                self.function.chunk.write(args.len() as u8, self.current_line);
            }

            // ── Field Access ────────────────────────────────
            Expr::Field { object, name } => {
                self.compile_expr(object)?;
                let idx = self.add_constant(Constant::String(name.clone()));
                self.emit_u16(OpCode::GetField, idx);
            }

            // ── Index Access ────────────────────────────────
            Expr::Index { object, index } => {
                self.compile_expr(object)?;
                self.compile_expr(index)?;
                self.emit(OpCode::Index);
            }

            // ── Return ──────────────────────────────────────
            Expr::Return(value) => {
                match value {
                    Some(v) => self.compile_expr(v)?,
                    None => self.emit(OpCode::Nil),
                }
                self.emit(OpCode::Return);
            }

            // ── List ────────────────────────────────────────
            Expr::List(items) => {
                for item in items {
                    self.compile_expr(item)?;
                }
                self.emit_u16(OpCode::BuildList, items.len() as u16);
            }

            // ── Range ───────────────────────────────────────
            Expr::Range { start, end, inclusive } => {
                self.compile_expr(start)?;
                self.compile_expr(end)?;
                self.emit_u8(OpCode::BuildRange, if *inclusive { 1 } else { 0 });
            }

            // ── Pipeline ────────────────────────────────────
            Expr::Pipeline { value, func } => {
                self.compile_expr(value)?;
                self.compile_expr(func)?;
                self.emit(OpCode::PipeCall);
            }

            // ── Lambda ──────────────────────────────────────
            Expr::Lambda { params, body } => {
                let func = self.compile_function("<lambda>", params, body)?;
                let idx = self.add_constant(Constant::Function(func));
                self.emit_u16(OpCode::Closure, idx);
            }

            // ── Struct Definition ───────────────────────────
            Expr::StructDef { name, .. } => {
                // Store struct type info as a constant
                let idx = self.add_constant(Constant::String(format!("__struct_{}", name)));
                self.emit_u16(OpCode::Constant, idx);
            }

            // ── Struct Literal ──────────────────────────────
            Expr::StructLit { name, fields } => {
                for (_, value) in fields {
                    self.compile_expr(value)?;
                }
                // Push field names
                for (fname, _) in fields {
                    let idx = self.add_constant(Constant::String(fname.clone()));
                    self.emit_u16(OpCode::Constant, idx);
                }
                let name_idx = self.add_constant(Constant::String(name.clone()));
                self.emit_u16(OpCode::CreateStruct, name_idx);
                self.function.chunk.write(fields.len() as u8, self.current_line);
            }

            // ── Match ───────────────────────────────────────
            Expr::Match { subject, arms } => {
                self.compile_expr(subject)?;
                self.compile_match(arms)?;
            }

            // ── Show / Println ──────────────────────────────
            Expr::Show(expr) => {
                self.compile_expr(expr)?;
                self.emit(OpCode::Show);
            }
            Expr::Println(expr) => {
                self.compile_expr(expr)?;
                self.emit(OpCode::Print);
            }

            // ── Break / Continue ────────────────────────────
            Expr::Break => {
                self.emit(OpCode::Nil);
                self.emit(OpCode::Return); // simplified: break = return nil from loop
            }
            Expr::Continue => {
                // Simplified: continue jumps back to loop start
                self.emit(OpCode::Nil);
            }

            Expr::MapLit(entries) => {
                for (key, value) in entries {
                    self.compile_expr(key)?;
                    self.compile_expr(value)?;
                }
                self.emit_u16(OpCode::BuildMap, entries.len() as u16);
            }
        }
        Ok(())
    }

    // ── Helper Methods ──────────────────────────────────────

    fn compile_binary_op(&mut self, op: &BinOp) -> CResult<()> {
        match op {
            BinOp::Add => self.emit(OpCode::Add),
            BinOp::Sub => self.emit(OpCode::Subtract),
            BinOp::Mul => self.emit(OpCode::Multiply),
            BinOp::Div => self.emit(OpCode::Divide),
            BinOp::Mod => self.emit(OpCode::Modulo),
            BinOp::Eq => self.emit(OpCode::Equal),
            BinOp::Ne => self.emit(OpCode::NotEqual),
            BinOp::Lt => self.emit(OpCode::Less),
            BinOp::Gt => self.emit(OpCode::Greater),
            BinOp::Le => self.emit(OpCode::LessEqual),
            BinOp::Ge => self.emit(OpCode::GreaterEqual),
            BinOp::And => self.emit(OpCode::And),
            BinOp::Or => self.emit(OpCode::Or),
        }
        Ok(())
    }

    fn compile_function(
        &mut self,
        name: &str,
        params: &[Param],
        body: &Expr,
    ) -> CResult<FunctionObject> {
        // Save current compiler state
        let prev_function = std::mem::replace(
            &mut self.function,
            FunctionObject::new(name.to_string(), params.len() as u8),
        );
        let prev_locals = std::mem::take(&mut self.locals);
        let prev_depth = self.scope_depth;

        self.scope_depth = 1;

        // Define parameters as locals
        for param in params {
            self.add_local(param.name.clone(), false);
        }

        // Compile body
        self.compile_expr(body)?;
        self.emit(OpCode::Return);

        // Restore state
        let compiled = std::mem::replace(&mut self.function, prev_function);
        self.locals = prev_locals;
        self.scope_depth = prev_depth;

        Ok(compiled)
    }

    fn compile_interpolated_string(&mut self, s: &str) -> CResult<()> {
        let chars: Vec<char> = s.chars().collect();
        let mut parts: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut has_interpolation = false;
        let mut i = 0;

        while i < chars.len() {
            if chars[i] == '{' {
                has_interpolation = true;
                // Save text before interpolation
                if !current.is_empty() {
                    let idx = self.add_constant(Constant::String(current.clone()));
                    self.emit_u16(OpCode::Constant, idx);
                    parts.push(current.clone());
                    current.clear();
                }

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
                parts.push(format!("{{{}}}", expr_str));

                // Parse and compile the expression
                let tokens = crate::lexer::Lexer::new(&expr_str).tokenize();
                let ast = crate::parser::Parser::new(tokens).parse().map_err(|e| {
                    CompileError {
                        message: format!("Error in string interpolation: {}", e.message),
                        line: self.current_line,
                    }
                })?;

                for expr in &ast {
                    self.compile_expr(expr)?;
                }

                i += 1; // skip }
            } else {
                current.push(chars[i]);
                i += 1;
            }
        }

        if !has_interpolation {
            // Plain string, no interpolation
            let idx = self.add_constant(Constant::String(s.to_string()));
            self.emit_u16(OpCode::Constant, idx);
        } else {
            // Push remaining text
            if !current.is_empty() {
                let idx = self.add_constant(Constant::String(current));
                self.emit_u16(OpCode::Constant, idx);
                parts.push(String::new());
            }
            // Concat all parts
            self.emit_u8(OpCode::Concat, parts.len() as u8);
        }

        Ok(())
    }

    fn compile_match(&mut self, arms: &[MatchArm]) -> CResult<()> {
        let mut end_jumps = Vec::new();

        for arm in arms {
            // Duplicate subject for comparison
            self.emit(OpCode::Dup);

            match &arm.pattern {
                Pattern::Wildcard => {
                    self.emit(OpCode::Pop); // pop duplicate
                    self.emit(OpCode::Pop); // pop original subject
                    self.compile_expr(&arm.body)?;
                    return Ok(());
                }
                Pattern::Literal(lit) => {
                    self.compile_expr(lit)?;
                    self.emit(OpCode::Equal);
                    let skip_jump = self.emit_jump(OpCode::JumpIfFalse);
                    self.emit(OpCode::Pop); // pop condition
                    self.emit(OpCode::Pop); // pop subject
                    self.compile_expr(&arm.body)?;
                    end_jumps.push(self.emit_jump(OpCode::Jump));
                    self.patch_jump(skip_jump);
                    self.emit(OpCode::Pop); // pop condition
                }
                Pattern::Ident(name) => {
                    self.emit(OpCode::Pop); // pop duplicate
                    // Bind value to name
                    self.begin_scope();
                    self.add_local(name.clone(), false);
                    // The subject is already on the stack as the value
                    self.compile_expr(&arm.body)?;
                    self.end_scope();
                    return Ok(());
                }
                Pattern::Range { .. } => {
                    // TODO: range patterns
                    self.emit(OpCode::Pop);
                }
            }
        }

        // No match found - push nil
        self.emit(OpCode::Pop); // pop subject
        self.emit(OpCode::Nil);

        // Patch all end jumps
        for jump in end_jumps {
            self.patch_jump(jump);
        }

        Ok(())
    }

    fn compile_variable_get(&mut self, name: &str) -> CResult<()> {
        // Check locals first
        if let Some(slot) = self.resolve_local(name) {
            self.emit_u16(OpCode::GetLocal, slot as u16);
        } else {
            let idx = self.add_constant(Constant::String(name.to_string()));
            self.emit_u16(OpCode::GetGlobal, idx);
        }
        Ok(())
    }

    fn compile_variable_set(&mut self, name: &str) -> CResult<()> {
        if let Some(slot) = self.resolve_local(name) {
            self.emit_u16(OpCode::SetLocal, slot as u16);
        } else {
            let idx = self.add_constant(Constant::String(name.to_string()));
            self.emit_u16(OpCode::SetGlobal, idx);
        }
        Ok(())
    }

    fn resolve_local(&self, name: &str) -> Option<usize> {
        for (i, local) in self.locals.iter().enumerate().rev() {
            if local.name == name {
                return Some(i);
            }
        }
        None
    }

    fn add_local(&mut self, name: String, mutable: bool) {
        self.locals.push(Local {
            name,
            depth: self.scope_depth,
            _mutable: mutable,
            _initialized: true,
        });
    }

    fn begin_scope(&mut self) {
        self.scope_depth += 1;
    }

    fn end_scope(&mut self) {
        self.scope_depth -= 1;
        while !self.locals.is_empty()
            && self.locals.last().unwrap().depth > self.scope_depth
        {
            self.locals.pop();
            self.emit(OpCode::Pop);
        }
    }

    fn add_constant(&mut self, value: Constant) -> u16 {
        self.function.chunk.add_constant(value)
    }

    fn emit(&mut self, op: OpCode) {
        self.function.chunk.write_op(op, self.current_line);
    }

    fn emit_u8(&mut self, op: OpCode, operand: u8) {
        self.function.chunk.write_op_u8(op, operand, self.current_line);
    }

    fn emit_u16(&mut self, op: OpCode, operand: u16) {
        self.function.chunk.write_op_u16(op, operand, self.current_line);
    }

    fn emit_jump(&mut self, op: OpCode) -> usize {
        self.emit(op);
        self.function.chunk.write(0xff, self.current_line);
        self.function.chunk.write(0xff, self.current_line);
        self.function.chunk.len() - 2
    }

    fn patch_jump(&mut self, offset: usize) {
        self.function.chunk.patch_jump(offset);
    }

    fn emit_loop(&mut self, loop_start: usize) {
        self.emit(OpCode::Loop);
        let offset = self.function.chunk.len() - loop_start + 2;
        if offset > u16::MAX as usize {
            panic!("Loop body too large");
        }
        self.function
            .chunk
            .write((offset >> 8) as u8, self.current_line);
        self.function
            .chunk
            .write(offset as u8, self.current_line);
    }
}