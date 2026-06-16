use super::token::*;

pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            source: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(&mut self) -> Vec<Spanned> {
        let mut tokens = Vec::new();

        loop {
            self.skip_whitespace();
            
            if self.is_at_end() {
                tokens.push(self.make_spanned(Token::Eof, self.pos, self.pos));
                break;
            }

            match self.scan_token() {
                Some(tok) => {
                    // Skip pure newlines for now (not significant)
                    if !matches!(tok.token, Token::Newline) {
                        tokens.push(tok);
                    }
                }
                None => {
                    if self.is_at_end() {
                        break;
                    }
                    let ch = self.advance().unwrap();
                    tokens.push(self.make_spanned(
                        Token::Error(format!("Unexpected character: '{}'", ch)),
                        self.pos - 1,
                        self.pos,
                    ));
                }
            }
        }

        tokens
    }

    fn scan_token(&mut self) -> Option<Spanned> {
        let start = self.pos;
        let ch = self.peek()?;

        match ch {
            '\n' => {
                self.advance();
                Some(self.make_spanned(Token::Newline, start, self.pos))
            }

            // Single-char tokens
            '(' => { self.advance(); Some(self.make_spanned(Token::LParen, start, self.pos)) }
            ')' => { self.advance(); Some(self.make_spanned(Token::RParen, start, self.pos)) }
            '{' => { self.advance(); Some(self.make_spanned(Token::LBrace, start, self.pos)) }
            '}' => { self.advance(); Some(self.make_spanned(Token::RBrace, start, self.pos)) }
            '[' => { self.advance(); Some(self.make_spanned(Token::LBracket, start, self.pos)) }
            ']' => { self.advance(); Some(self.make_spanned(Token::RBracket, start, self.pos)) }
            ',' => { self.advance(); Some(self.make_spanned(Token::Comma, start, self.pos)) }
            ';' => { self.advance(); Some(self.make_spanned(Token::Semicolon, start, self.pos)) }
            '~' => { self.advance(); Some(self.make_spanned(Token::Tilde, start, self.pos)) }
            '@' => { self.advance(); Some(self.make_spanned(Token::At, start, self.pos)) }
            '#' => { self.advance(); Some(self.make_spanned(Token::Hash, start, self.pos)) }

            // Multi-char operators
            '+' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::PlusEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Plus, start, self.pos))
                }
            }
            '-' => {
                self.advance();
                if self.match_char('>') {
                    Some(self.make_spanned(Token::Arrow, start, self.pos))
                } else if self.match_char('=') {
                    Some(self.make_spanned(Token::MinusEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Minus, start, self.pos))
                }
            }
            '*' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::StarEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Star, start, self.pos))
                }
            }
            '/' => {
                self.advance();
                if self.match_char('/') {
                    // Line comment
                    while self.peek() != Some('\n') && !self.is_at_end() {
                        self.advance();
                    }
                    // Return next token instead
                    self.skip_whitespace();
                    self.scan_token()
                } else if self.match_char('*') {
                    // Block comment
                    self.scan_block_comment();
                    self.skip_whitespace();
                    self.scan_token()
                } else if self.match_char('=') {
                    Some(self.make_spanned(Token::SlashEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Slash, start, self.pos))
                }
            }
            '%' => {
                self.advance();
                Some(self.make_spanned(Token::Percent, start, self.pos))
            }
            '=' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::EqEq, start, self.pos))
                } else if self.match_char('>') {
                    Some(self.make_spanned(Token::FatArrow, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Eq, start, self.pos))
                }
            }
            '!' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::BangEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Bang, start, self.pos))
                }
            }
            '<' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::LtEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Lt, start, self.pos))
                }
            }
            '>' => {
                self.advance();
                if self.match_char('=') {
                    Some(self.make_spanned(Token::GtEq, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Gt, start, self.pos))
                }
            }
            '&' => {
                self.advance();
                if self.match_char('&') {
                    Some(self.make_spanned(Token::And, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Ampersand, start, self.pos))
                }
            }
            '|' => {
                self.advance();
                if self.match_char('|') {
                    Some(self.make_spanned(Token::Or, start, self.pos))
                } else if self.match_char('>') {
                    Some(self.make_spanned(Token::PipeGt, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Pipe, start, self.pos))
                }
            }
            '^' => {
                self.advance();
                Some(self.make_spanned(Token::Caret, start, self.pos))
            }
            '?' => {
                self.advance();
                if self.match_char('.') {
                    Some(self.make_spanned(Token::QuestionDot, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Question, start, self.pos))
                }
            }
            '.' => {
                self.advance();
                if self.match_char('.') {
                    if self.match_char('=') {
                        Some(self.make_spanned(Token::DotDotEq, start, self.pos))
                    } else {
                        Some(self.make_spanned(Token::DotDot, start, self.pos))
                    }
                } else {
                    Some(self.make_spanned(Token::Dot, start, self.pos))
                }
            }
            ':' => {
                self.advance();
                if self.match_char(':') {
                    Some(self.make_spanned(Token::ColonColon, start, self.pos))
                } else {
                    Some(self.make_spanned(Token::Colon, start, self.pos))
                }
            }

            // Strings
            '"' => Some(self.scan_string()),

            // Numbers
            c if c.is_ascii_digit() => Some(self.scan_number()),

            // Identifiers & keywords
            c if c.is_alphabetic() || c == '_' => Some(self.scan_identifier()),

            _ => None,
        }
    }

    fn scan_string(&mut self) -> Spanned {
        let start = self.pos;
        self.advance(); // consume opening "

        let mut value = String::new();

        loop {
            match self.peek() {
                None | Some('\n') => {
                    return self.make_spanned(
                        Token::Error("Unterminated string".to_string()),
                        start,
                        self.pos,
                    );
                }
                Some('"') => {
                    self.advance();
                    break;
                }
                Some('\\') => {
                    self.advance();
                    match self.advance() {
                        Some('n') => value.push('\n'),
                        Some('t') => value.push('\t'),
                        Some('r') => value.push('\r'),
                        Some('\\') => value.push('\\'),
                        Some('"') => value.push('"'),
                        Some('0') => value.push('\0'),
                        Some(c) => {
                            value.push('\\');
                            value.push(c);
                        }
                        None => {
                            return self.make_spanned(
                                Token::Error("Unterminated escape".to_string()),
                                start,
                                self.pos,
                            );
                        }
                    }
                }
                Some('{') => {
                    // For now, treat interpolation as regular chars
                    // We'll handle it properly in the parser later
                    value.push(self.advance().unwrap());
                }
                Some(c) => {
                    value.push(c);
                    self.advance();
                }
            }
        }

        self.make_spanned(Token::Str(value), start, self.pos)
    }

    fn scan_number(&mut self) -> Spanned {
        let start = self.pos;
        let mut is_float = false;

        // Check for hex, binary, octal
        if self.peek() == Some('0') {
            match self.peek_next() {
                Some('x') | Some('X') => return self.scan_hex(start),
                Some('b') | Some('B') => return self.scan_binary(start),
                Some('o') | Some('O') => return self.scan_octal(start),
                _ => {}
            }
        }

        // Integer part
        while self.peek().map(|c| c.is_ascii_digit() || c == '_').unwrap_or(false) {
            self.advance();
        }

        // Fractional part
        if self.peek() == Some('.')
            && self.peek_next().map(|c| c.is_ascii_digit()).unwrap_or(false)
        {
            is_float = true;
            self.advance(); // consume '.'
            while self.peek().map(|c| c.is_ascii_digit() || c == '_').unwrap_or(false) {
                self.advance();
            }
        }

        // Exponent
        if self.peek() == Some('e') || self.peek() == Some('E') {
            is_float = true;
            self.advance();
            if self.peek() == Some('+') || self.peek() == Some('-') {
                self.advance();
            }
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.advance();
            }
        }

        let text: String = self.source[start..self.pos]
            .iter()
            .filter(|&&c| c != '_')
            .collect();

        if is_float {
            match text.parse::<f64>() {
                Ok(n) => self.make_spanned(Token::Float(n), start, self.pos),
                Err(_) => self.make_spanned(
                    Token::Error(format!("Invalid float: {}", text)),
                    start,
                    self.pos,
                ),
            }
        } else {
            match text.parse::<i64>() {
                Ok(n) => self.make_spanned(Token::Int(n), start, self.pos),
                Err(_) => self.make_spanned(
                    Token::Error(format!("Invalid integer: {}", text)),
                    start,
                    self.pos,
                ),
            }
        }
    }

    fn scan_hex(&mut self, start: usize) -> Spanned {
        self.advance(); // '0'
        self.advance(); // 'x'
        let hex_start = self.pos;

        while self.peek().map(|c| c.is_ascii_hexdigit() || c == '_').unwrap_or(false) {
            self.advance();
        }

        if self.pos == hex_start {
            return self.make_spanned(
                Token::Error("Expected hex digits after 0x".to_string()),
                start,
                self.pos,
            );
        }

        let hex: String = self.source[hex_start..self.pos]
            .iter()
            .filter(|&&c| c != '_')
            .collect();

        match i64::from_str_radix(&hex, 16) {
            Ok(n) => self.make_spanned(Token::Int(n), start, self.pos),
            Err(_) => self.make_spanned(
                Token::Error(format!("Invalid hex: 0x{}", hex)),
                start,
                self.pos,
            ),
        }
    }

    fn scan_binary(&mut self, start: usize) -> Spanned {
        self.advance(); // '0'
        self.advance(); // 'b'
        let bin_start = self.pos;

        while self.peek().map(|c| c == '0' || c == '1' || c == '_').unwrap_or(false) {
            self.advance();
        }

        if self.pos == bin_start {
            return self.make_spanned(
                Token::Error("Expected binary digits after 0b".to_string()),
                start,
                self.pos,
            );
        }

        let bin: String = self.source[bin_start..self.pos]
            .iter()
            .filter(|&&c| c != '_')
            .collect();

        match i64::from_str_radix(&bin, 2) {
            Ok(n) => self.make_spanned(Token::Int(n), start, self.pos),
            Err(_) => self.make_spanned(
                Token::Error(format!("Invalid binary: 0b{}", bin)),
                start,
                self.pos,
            ),
        }
    }

    fn scan_octal(&mut self, start: usize) -> Spanned {
        self.advance(); // '0'
        self.advance(); // 'o'
        let oct_start = self.pos;

        while self.peek().map(|c| ('0'..='7').contains(&c) || c == '_').unwrap_or(false) {
            self.advance();
        }

        if self.pos == oct_start {
            return self.make_spanned(
                Token::Error("Expected octal digits after 0o".to_string()),
                start,
                self.pos,
            );
        }

        let oct: String = self.source[oct_start..self.pos]
            .iter()
            .filter(|&&c| c != '_')
            .collect();

        match i64::from_str_radix(&oct, 8) {
            Ok(n) => self.make_spanned(Token::Int(n), start, self.pos),
            Err(_) => self.make_spanned(
                Token::Error(format!("Invalid octal: 0o{}", oct)),
                start,
                self.pos,
            ),
        }
    }

    fn scan_identifier(&mut self) -> Spanned {
        let start = self.pos;

        while self.peek().map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false) {
            self.advance();
        }

        let text: String = self.source[start..self.pos].iter().collect();

        let token = match lookup_keyword(&text) {
            Some(kw) => kw,
            None => Token::Ident(text),
        };

        self.make_spanned(token, start, self.pos)
    }

    fn scan_block_comment(&mut self) {
        let mut depth = 1;
        while depth > 0 && !self.is_at_end() {
            if self.peek() == Some('/') && self.peek_next() == Some('*') {
                self.advance();
                self.advance();
                depth += 1;
            } else if self.peek() == Some('*') && self.peek_next() == Some('/') {
                self.advance();
                self.advance();
                depth -= 1;
            } else {
                self.advance();
            }
        }
    }

    // ── Helpers ──────────────────────────────────────────────

    fn peek(&self) -> Option<char> {
        self.source.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.source.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.source.len()
    }

    fn make_spanned(&self, token: Token, start: usize, end: usize) -> Spanned {
        Spanned::new(token, Span::new(start, end, self.line, self.col))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(input: &str) -> Vec<Token> {
        Lexer::new(input)
            .tokenize()
            .into_iter()
            .map(|s| s.token)
            .filter(|t| !matches!(t, Token::Eof))
            .collect()
    }

    #[test]
    fn test_numbers() {
        assert_eq!(tokens("42"), vec![Token::Int(42)]);
        assert_eq!(tokens("3.14"), vec![Token::Float(3.14)]);
        assert_eq!(tokens("1_000_000"), vec![Token::Int(1_000_000)]);
        assert_eq!(tokens("0xFF"), vec![Token::Int(255)]);
        assert_eq!(tokens("0b1010"), vec![Token::Int(10)]);
        assert_eq!(tokens("0o77"), vec![Token::Int(63)]);
    }

    #[test]
    fn test_strings() {
        assert_eq!(tokens(r#""hello""#), vec![Token::Str("hello".into())]);
        assert_eq!(tokens(r#""a\nb""#), vec![Token::Str("a\nb".into())]);
    }

    #[test]
    fn test_keywords() {
        assert_eq!(tokens("let var fn if else"), vec![
            Token::Let, Token::Var, Token::Fn, Token::If, Token::Else,
        ]);
        assert_eq!(tokens("true false nil"), vec![
            Token::Bool(true), Token::Bool(false), Token::Nil,
        ]);
    }

    #[test]
    fn test_operators() {
        assert_eq!(tokens("+ - * / %"), vec![
            Token::Plus, Token::Minus, Token::Star, Token::Slash, Token::Percent,
        ]);
        assert_eq!(tokens("== != < > <= >="), vec![
            Token::EqEq, Token::BangEq, Token::Lt, Token::Gt, Token::LtEq, Token::GtEq,
        ]);
        assert_eq!(tokens("-> => |>"), vec![
            Token::Arrow, Token::FatArrow, Token::PipeGt,
        ]);
    }

    #[test]
    fn test_let_statement() {
        assert_eq!(tokens("let x = 42"), vec![
            Token::Let, Token::Ident("x".into()), Token::Eq, Token::Int(42),
        ]);
    }

    #[test]
    fn test_comments() {
        assert_eq!(tokens("42 // comment"), vec![Token::Int(42)]);
        assert_eq!(tokens("42 /* block */ 43"), vec![Token::Int(42), Token::Int(43)]);
    }
}