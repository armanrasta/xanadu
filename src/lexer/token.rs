use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Nil,

    // Identifier
    Ident(String),

    // Keywords
    Let,
    Var,
    Const,
    Fn,
    Return,
    If,
    Else,
    Match,
    For,
    While,
    In,
    Break,
    Continue,
    Struct,
    Enum,
    Trait,
    Impl,
    Extend,
    Pub,
    Use,
    Catch,
    Throw,
    Await,
    Spawn,
    Defer,
    Comptime,
    Component,
    View,
    Test,
    SelfKw,
    Type,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
    Bang,
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    PipeGt,      // |>
    Question,    // ?
    QuestionDot, // ?.
    DotDot,      // ..
    DotDotEq,    // ..=

    // Assignment
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,

    // Arrows
    Arrow,    // ->
    FatArrow, // =>

    // Delimiters
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    ColonColon,
    Semicolon,
    Dot,
    At,       // @
    Hash,     // #

    // Special
    Newline,
    Eof,
    Error(String),
}

impl Token {
    pub fn is_eof(&self) -> bool {
        matches!(self, Token::Eof)
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Int(n) => write!(f, "{}", n),
            Token::Float(n) => write!(f, "{}", n),
            Token::Str(s) => write!(f, "\"{}\"", s),
            Token::Bool(b) => write!(f, "{}", b),
            Token::Nil => write!(f, "nil"),
            Token::Ident(s) => write!(f, "{}", s),
            Token::Let => write!(f, "let"),
            Token::Var => write!(f, "var"),
            Token::Fn => write!(f, "fn"),
            Token::Return => write!(f, "return"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::For => write!(f, "for"),
            Token::While => write!(f, "while"),
            Token::In => write!(f, "in"),
            Token::Struct => write!(f, "struct"),
            Token::Enum => write!(f, "enum"),
            Token::Trait => write!(f, "trait"),
            Token::Impl => write!(f, "impl"),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Eq => write!(f, "="),
            Token::EqEq => write!(f, "=="),
            Token::BangEq => write!(f, "!="),
            Token::Lt => write!(f, "<"),
            Token::Gt => write!(f, ">"),
            Token::LtEq => write!(f, "<="),
            Token::GtEq => write!(f, ">="),
            Token::Arrow => write!(f, "->"),
            Token::FatArrow => write!(f, "=>"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::Comma => write!(f, ","),
            Token::Colon => write!(f, ":"),
            Token::Dot => write!(f, "."),
            Token::Eof => write!(f, "EOF"),
            _ => write!(f, "{:?}", self),
        }
    }
}

/// Span tracks where a token is in source code
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, col: usize) -> Self {
        Span { start, end, line, col }
    }
}

/// Token with its location
#[derive(Debug, Clone)]
pub struct Spanned {
    pub token: Token,
    pub span: Span,
}

impl Spanned {
    pub fn new(token: Token, span: Span) -> Self {
        Spanned { token, span }
    }
}

/// Look up whether an identifier is a keyword
pub fn lookup_keyword(word: &str) -> Option<Token> {
    match word {
        "let" => Some(Token::Let),
        "var" => Some(Token::Var),
        "const" => Some(Token::Const),
        "fn" => Some(Token::Fn),
        "return" => Some(Token::Return),
        "if" => Some(Token::If),
        "else" => Some(Token::Else),
        "match" => Some(Token::Match),
        "for" => Some(Token::For),
        "while" => Some(Token::While),
        "in" => Some(Token::In),
        "break" => Some(Token::Break),
        "continue" => Some(Token::Continue),
        "struct" => Some(Token::Struct),
        "enum" => Some(Token::Enum),
        "trait" => Some(Token::Trait),
        "impl" => Some(Token::Impl),
        "extend" => Some(Token::Extend),
        "pub" => Some(Token::Pub),
        "use" => Some(Token::Use),
        "catch" => Some(Token::Catch),
        "throw" => Some(Token::Throw),
        "await" => Some(Token::Await),
        "spawn" => Some(Token::Spawn),
        "defer" => Some(Token::Defer),
        "comptime" => Some(Token::Comptime),
        "component" => Some(Token::Component),
        "view" => Some(Token::View),
        "test" => Some(Token::Test),
        "self" => Some(Token::SelfKw),
        "type" => Some(Token::Type),
        "true" => Some(Token::Bool(true)),
        "false" => Some(Token::Bool(false)),
        "nil" => Some(Token::Nil),
        "and" => Some(Token::And),
        "or" => Some(Token::Or),
        "not" => Some(Token::Bang),
        _ => None,
    }
}