/// Every node in the Xanadu AST
#[derive(Debug, Clone)]
pub enum Expr {
    // Literals
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    BoolLit(bool),
    NilLit,

    // Identifier
    Ident(String),

    // Binary: left op right
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },

    // Unary: op operand
    Unary {
        op: UnOp,
        operand: Box<Expr>,
    },

    // let x = expr  /  var x = expr
    Let {
        name: String,
        mutable: bool,
        ty: Option<String>,
        value: Box<Expr>,
    },

    // x = expr
    Assign {
        name: String,
        value: Box<Expr>,
    },

    // x += expr, x -= expr, etc.
    AssignOp {
        name: String,
        op: BinOp,
        value: Box<Expr>,
    },

    // Block { stmts; expr? }
    Block(Vec<Expr>),

    // if cond { then } else { else_ }
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },

    // while cond { body }
    While {
        condition: Box<Expr>,
        body: Box<Expr>,
    },

    // for name in iterable { body }
    For {
        name: String,
        iterable: Box<Expr>,
        body: Box<Expr>,
    },

    // fn name(params) -> ret { body }
    FnDef {
        name: String,
        params: Vec<Param>,
        return_type: Option<String>,
        body: Box<Expr>,
    },

    // expr(args)
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },

    // expr.field
    Field {
        object: Box<Expr>,
        name: String,
    },

    // expr.method(args)
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },

    // return expr
    Return(Option<Box<Expr>>),

    // break
    Break,

    // continue
    Continue,

    // [a, b, c]
    List(Vec<Expr>),

    // { "a": 1, "b": 2 }
    MapLit(Vec<(Expr, Expr)>),

    // a..b  or  a..=b
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },

    // a |> b
    Pipeline {
        value: Box<Expr>,
        func: Box<Expr>,
    },

    // (a, b) => expr   or  (a, b) => { body }
    Lambda {
        params: Vec<Param>,
        body: Box<Expr>,
    },

    // Index: expr[index]
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },

    // struct Name { fields }
    StructDef {
        name: String,
        fields: Vec<FieldDef>,
    },

    // Name { field: value, ... }
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
    },

    // show(expr)  -- visual output
    Show(Box<Expr>),

    // println(expr)  -- text output
    Println(Box<Expr>),

    // match expr { arms }
    Match {
        subject: Box<Expr>,
        arms: Vec<MatchArm>,
    },
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Option<String>,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: String,
    pub ty: String,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expr,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard,                    // _
    Literal(Expr),               // 42, "hello", true
    Ident(String),               // x (binds value)
    Range {                      // 0..10
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
}

impl BinOp {
    pub fn symbol(&self) -> &str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Gt => ">",
            BinOp::Le => "<=",
            BinOp::Ge => ">=",
            BinOp::And => "and",
            BinOp::Or => "or",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
}