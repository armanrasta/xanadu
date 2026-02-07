use crate::lexer::token::*;
use crate::ast::*;

pub struct Parser {
    tokens: Vec<Spanned>,
    pos: usize,
}

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Parse error at line {}: {}", self.span.line, self.message)
    }
}

type PResult<T> = Result<T, ParseError>;

impl Parser {
    pub fn new(tokens: Vec<Spanned>) -> Self {
        Parser { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> PResult<Vec<Expr>> {
        let mut stmts = Vec::new();

        while !self.is_at_end() {
            stmts.push(self.parse_statement()?);
        }

        Ok(stmts)
    }

    // ── Statements ──────────────────────────────────────────

    fn parse_statement(&mut self) -> PResult<Expr> {
        match self.current_token() {
            Token::Let => self.parse_let(false),
            Token::Var => self.parse_let(true),
            Token::Fn => self.parse_fn_def(),
            Token::If => self.parse_if(),
            Token::While => self.parse_while(),
            Token::For => self.parse_for(),
            Token::Return => self.parse_return(),
            Token::Break => { self.advance(); Ok(Expr::Break) }
            Token::Continue => { self.advance(); Ok(Expr::Continue) }
            Token::Struct => self.parse_struct_def(),
            Token::Match => self.parse_match(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let(&mut self, mutable: bool) -> PResult<Expr> {
        self.advance(); // consume let/var

        let name = self.expect_ident()?;

        let ty = if self.check(&Token::Colon) {
            self.advance();
            Some(self.expect_ident()?)
        } else {
            None
        };

        self.expect(&Token::Eq)?;
        let value = self.parse_expression()?;

        Ok(Expr::Let {
            name,
            mutable,
            ty,
            value: Box::new(value),
        })
    }

    fn parse_fn_def(&mut self) -> PResult<Expr> {
        self.advance(); // consume fn

        let name = self.expect_ident()?;
        self.expect(&Token::LParen)?;
        let params = self.parse_params()?;
        self.expect(&Token::RParen)?;

        let return_type = if self.check(&Token::Arrow) {
            self.advance();
            Some(self.expect_ident()?)
        } else {
            None
        };

        // Short form: fn name(params) -> Type = expr
        let body = if self.check(&Token::Eq) {
            self.advance();
            self.parse_expression()?
        } else {
            self.parse_block()?
        };

        Ok(Expr::FnDef {
            name,
            params,
            return_type,
            body: Box::new(body),
        })
    }

    fn parse_params(&mut self) -> PResult<Vec<Param>> {
        let mut params = Vec::new();

        if self.check(&Token::RParen) {
            return Ok(params);
        }

        loop {
            let name = self.expect_ident()?;

            let ty = if self.check(&Token::Colon) {
                self.advance();
                Some(self.expect_ident()?)
            } else {
                None
            };

            let default = if self.check(&Token::Eq) {
                self.advance();
                Some(self.parse_expression()?)
            } else {
                None
            };

            params.push(Param { name, ty, default });

            if !self.check(&Token::Comma) {
                break;
            }
            self.advance(); // consume comma
        }

        Ok(params)
    }

    fn parse_if(&mut self) -> PResult<Expr> {
        self.advance(); // consume if

        let condition = self.parse_expression()?;
        let then_branch = self.parse_block()?;

        let else_branch = if self.check(&Token::Else) {
            self.advance();
            if self.check(&Token::If) {
                Some(Box::new(self.parse_if()?))
            } else {
                Some(Box::new(self.parse_block()?))
            }
        } else {
            None
        };

        Ok(Expr::If {
            condition: Box::new(condition),
            then_branch: Box::new(then_branch),
            else_branch,
        })
    }

    fn parse_while(&mut self) -> PResult<Expr> {
        self.advance(); // consume while
        let condition = self.parse_expression()?;
        let body = self.parse_block()?;

        Ok(Expr::While {
            condition: Box::new(condition),
            body: Box::new(body),
        })
    }

    fn parse_for(&mut self) -> PResult<Expr> {
        self.advance(); // consume for
        let name = self.expect_ident()?;
        self.expect(&Token::In)?;
        let iterable = self.parse_expression()?;
        let body = self.parse_block()?;

        Ok(Expr::For {
            name,
            iterable: Box::new(iterable),
            body: Box::new(body),
        })
    }

    fn parse_return(&mut self) -> PResult<Expr> {
        self.advance(); // consume return

        if self.check(&Token::RBrace) || self.is_at_end() {
            Ok(Expr::Return(None))
        } else {
            let value = self.parse_expression()?;
            Ok(Expr::Return(Some(Box::new(value))))
        }
    }

    fn parse_struct_def(&mut self) -> PResult<Expr> {
        self.advance(); // consume struct
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;

        let mut fields = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let field_name = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let field_type = self.expect_ident()?;
            fields.push(FieldDef {
                name: field_name,
                ty: field_type,
            });
            // Optional comma
            if self.check(&Token::Comma) {
                self.advance();
            }
        }
        self.expect(&Token::RBrace)?;

        Ok(Expr::StructDef { name, fields })
    }

    fn parse_match(&mut self) -> PResult<Expr> {
        self.advance(); // consume match
        let subject = self.parse_expression()?;
        self.expect(&Token::LBrace)?;

        let mut arms = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let pattern = self.parse_pattern()?;
            self.expect(&Token::FatArrow)?;
            let body = if self.check(&Token::LBrace) {
                self.parse_block()?
            } else {
                self.parse_expression()?
            };
            // Optional comma
            if self.check(&Token::Comma) {
                self.advance();
            }
            arms.push(MatchArm { pattern, body });
        }
        self.expect(&Token::RBrace)?;

        Ok(Expr::Match {
            subject: Box::new(subject),
            arms,
        })
    }

    fn parse_pattern(&mut self) -> PResult<Pattern> {
        match self.current_token() {
            Token::Ident(ref s) if s == "_" => {
                self.advance();
                Ok(Pattern::Wildcard)
            }
            Token::Ident(_) => {
                let name = self.expect_ident()?;
                Ok(Pattern::Ident(name))
            }
            Token::Int(_) | Token::Float(_) | Token::Str(_) | Token::Bool(_) | Token::Nil => {
                let lit = self.parse_primary()?;
                Ok(Pattern::Literal(lit))
            }
            _ => Err(self.error("Expected pattern")),
        }
    }

    fn parse_block(&mut self) -> PResult<Expr> {
        self.expect(&Token::LBrace)?;
        let mut stmts = Vec::new();

        while !self.check(&Token::RBrace) && !self.is_at_end() {
            stmts.push(self.parse_statement()?);
        }

        self.expect(&Token::RBrace)?;
        Ok(Expr::Block(stmts))
    }

    fn parse_expression_statement(&mut self) -> PResult<Expr> {
        let expr = self.parse_expression()?;

        // Check for assignment: ident = expr
        if let Expr::Ident(ref name) = expr {
            if self.check(&Token::Eq) {
                self.advance();
                let value = self.parse_expression()?;
                return Ok(Expr::Assign {
                    name: name.clone(),
                    value: Box::new(value),
                });
            }
            // Compound assignment: ident += expr
            if let Some(op) = self.check_assign_op() {
                self.advance();
                let value = self.parse_expression()?;
                return Ok(Expr::AssignOp {
                    name: name.clone(),
                    op,
                    value: Box::new(value),
                });
            }
        }

        Ok(expr)
    }

    // ── Expressions (Pratt parser / precedence climbing) ────

    fn parse_expression(&mut self) -> PResult<Expr> {
        self.parse_pipeline()
    }

    fn parse_pipeline(&mut self) -> PResult<Expr> {
        let mut expr = self.parse_or()?;

        while self.check(&Token::PipeGt) {
            self.advance();
            let func = self.parse_or()?;
            expr = Expr::Pipeline {
                value: Box::new(expr),
                func: Box::new(func),
            };
        }

        Ok(expr)
    }

    fn parse_or(&mut self) -> PResult<Expr> {
        let mut left = self.parse_and()?;

        while self.check(&Token::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::Or,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> PResult<Expr> {
        let mut left = self.parse_equality()?;

        while self.check(&Token::And) {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::And,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> PResult<Expr> {
        let mut left = self.parse_comparison()?;

        loop {
            let op = match self.current_token() {
                Token::EqEq => BinOp::Eq,
                Token::BangEq => BinOp::Ne,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> PResult<Expr> {
        let mut left = self.parse_range()?;

        loop {
            let op = match self.current_token() {
                Token::Lt => BinOp::Lt,
                Token::Gt => BinOp::Gt,
                Token::LtEq => BinOp::Le,
                Token::GtEq => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_range()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_range(&mut self) -> PResult<Expr> {
        let left = self.parse_addition()?;

        if self.check(&Token::DotDot) {
            self.advance();
            let right = self.parse_addition()?;
            return Ok(Expr::Range {
                start: Box::new(left),
                end: Box::new(right),
                inclusive: false,
            });
        }

        if self.check(&Token::DotDotEq) {
            self.advance();
            let right = self.parse_addition()?;
            return Ok(Expr::Range {
                start: Box::new(left),
                end: Box::new(right),
                inclusive: true,
            });
        }

        Ok(left)
    }

    fn parse_addition(&mut self) -> PResult<Expr> {
        let mut left = self.parse_multiplication()?;

        loop {
            let op = match self.current_token() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplication()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplication(&mut self) -> PResult<Expr> {
        let mut left = self.parse_unary()?;

        loop {
            let op = match self.current_token() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> PResult<Expr> {
        match self.current_token() {
            Token::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Neg,
                    operand: Box::new(operand),
                })
            }
            Token::Bang => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnOp::Not,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_call(),
        }
    }

    fn parse_call(&mut self) -> PResult<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.check(&Token::LParen) {
                self.advance();
                let args = self.parse_args()?;
                self.expect(&Token::RParen)?;
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args,
                };
            } else if self.check(&Token::Dot) {
                self.advance();
                let name = self.expect_ident()?;

                if self.check(&Token::LParen) {
                    self.advance();
                    let args = self.parse_args()?;
                    self.expect(&Token::RParen)?;
                    expr = Expr::MethodCall {
                        object: Box::new(expr),
                        method: name,
                        args,
                    };
                } else {
                    expr = Expr::Field {
                        object: Box::new(expr),
                        name,
                    };
                }
            } else if self.check(&Token::LBracket) {
                self.advance();
                let index = self.parse_expression()?;
                self.expect(&Token::RBracket)?;
                expr = Expr::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_args(&mut self) -> PResult<Vec<Expr>> {
        let mut args = Vec::new();

        if self.check(&Token::RParen) {
            return Ok(args);
        }

        loop {
            args.push(self.parse_expression()?);
            if !self.check(&Token::Comma) {
                break;
            }
            self.advance();
        }

        Ok(args)
    }

    fn parse_primary(&mut self) -> PResult<Expr> {
        let token = self.current_token();

        match token {
            Token::Int(n) => {
                let n = n;
                self.advance();
                Ok(Expr::IntLit(n))
            }
            Token::Float(n) => {
                let n = n;
                self.advance();
                Ok(Expr::FloatLit(n))
            }
            Token::Str(s) => {
                let s = s;
                self.advance();
                Ok(Expr::StringLit(s))
            }
            Token::Bool(b) => {
                let b = b;
                self.advance();
                Ok(Expr::BoolLit(b))
            }
            Token::Nil => {
                self.advance();
                Ok(Expr::NilLit)
            }
            Token::Ident(name) => {
                let name = name;
                self.advance();

                // Check for struct literal: Name { field: value }
                if name.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
                    && self.check(&Token::LBrace)
                {
                    return self.parse_struct_literal(name);
                }

                Ok(Expr::Ident(name))
            }
            Token::LParen => {
                self.advance();

                // Check for lambda: (params) => body
                if self.check_lambda_start() {
                    return self.parse_lambda();
                }

                let expr = self.parse_expression()?;
                self.expect(&Token::RParen)?;
                Ok(expr)
            }
            Token::LBracket => self.parse_list_literal(),
            Token::LBrace => self.parse_block(),
            Token::If => self.parse_if(),
            Token::Match => self.parse_match(),

            _ => Err(self.error(&format!("Unexpected token: {}", token))),
        }
    }

    fn parse_list_literal(&mut self) -> PResult<Expr> {
        self.advance(); // consume [
        let mut elements = Vec::new();

        if !self.check(&Token::RBracket) {
            loop {
                elements.push(self.parse_expression()?);
                if !self.check(&Token::Comma) {
                    break;
                }
                self.advance();
            }
        }

        self.expect(&Token::RBracket)?;
        Ok(Expr::List(elements))
    }

    fn parse_struct_literal(&mut self, name: String) -> PResult<Expr> {
        self.expect(&Token::LBrace)?;
        let mut fields = Vec::new();

        while !self.check(&Token::RBrace) && !self.is_at_end() {
            let field_name = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let value = self.parse_expression()?;
            fields.push((field_name, value));
            if self.check(&Token::Comma) {
                self.advance();
            }
        }

        self.expect(&Token::RBrace)?;
        Ok(Expr::StructLit { name, fields })
    }

    fn check_lambda_start(&self) -> bool {
        // Heuristic: if we see ) => then it's a lambda
        let mut depth = 1;
        let mut i = self.pos;

        while i < self.tokens.len() {
            match &self.tokens[i].token {
                Token::LParen => depth += 1,
                Token::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        // Check if next token is =>
                        return i + 1 < self.tokens.len()
                            && matches!(self.tokens[i + 1].token, Token::FatArrow);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        false
    }

    fn parse_lambda(&mut self) -> PResult<Expr> {
        // We're inside ( already
        let params = self.parse_params()?;
        self.expect(&Token::RParen)?;
        self.expect(&Token::FatArrow)?;

        let body = if self.check(&Token::LBrace) {
            self.parse_block()?
        } else {
            self.parse_expression()?
        };

        Ok(Expr::Lambda {
            params,
            body: Box::new(body),
        })
    }

    // ── Helper methods ──────────────────────────────────────

    fn current_token(&self) -> Token {
        self.tokens
            .get(self.pos)
            .map(|s| s.token.clone())
            .unwrap_or(Token::Eof)
    }

    fn current_span(&self) -> Span {
        self.tokens
            .get(self.pos)
            .map(|s| s.span)
            .unwrap_or(Span::new(0, 0, 0, 0))
    }

    fn advance(&mut self) -> Token {
        let tok = self.current_token();
        self.pos += 1;
        tok
    }

    fn check(&self, expected: &Token) -> bool {
        std::mem::discriminant(&self.current_token()) == std::mem::discriminant(expected)
    }

    fn expect(&mut self, expected: &Token) -> PResult<Token> {
        if self.check(expected) {
            Ok(self.advance())
        } else {
            Err(self.error(&format!(
                "Expected '{}', got '{}'",
                expected,
                self.current_token()
            )))
        }
    }

    fn expect_ident(&mut self) -> PResult<String> {
        match self.current_token() {
            Token::Ident(name) => {
                self.advance();
                Ok(name)
            }
            other => Err(self.error(&format!("Expected identifier, got '{}'", other))),
        }
    }

    fn check_assign_op(&self) -> Option<BinOp> {
        match self.current_token() {
            Token::PlusEq => Some(BinOp::Add),
            Token::MinusEq => Some(BinOp::Sub),
            Token::StarEq => Some(BinOp::Mul),
            Token::SlashEq => Some(BinOp::Div),
            _ => None,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current_token().is_eof()
    }

    fn error(&self, message: &str) -> ParseError {
        ParseError {
            message: message.to_string(),
            span: self.current_span(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(input: &str) -> Vec<Expr> {
        let tokens = Lexer::new(input).tokenize();
        Parser::new(tokens).parse().unwrap()
    }

    #[test]
    fn test_let() {
        let stmts = parse("let x = 42");
        assert!(matches!(&stmts[0], Expr::Let { name, mutable: false, .. } if name == "x"));
    }

    #[test]
    fn test_var() {
        let stmts = parse("var count = 0");
        assert!(matches!(&stmts[0], Expr::Let { name, mutable: true, .. } if name == "count"));
    }

    #[test]
    fn test_arithmetic() {
        let stmts = parse("2 + 3 * 4");
        // Should be Add(2, Mul(3, 4)) due to precedence
        assert!(matches!(&stmts[0], Expr::Binary { op: BinOp::Add, .. }));
    }

    #[test]
    fn test_function() {
        let stmts = parse("fn add(a: Int, b: Int) -> Int { a + b }");
        assert!(matches!(&stmts[0], Expr::FnDef { name, .. } if name == "add"));
    }

    #[test]
    fn test_if_else() {
        let stmts = parse("if x > 0 { 1 } else { 0 }");
        assert!(matches!(&stmts[0], Expr::If { .. }));
    }
}