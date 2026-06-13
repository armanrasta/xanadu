use serde::{Serialize, Deserialize};

/// Every instruction the Xanadu VM can execute
/// Each opcode is one byte. Operands follow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum OpCode {
    // ── Constants & Variables ────────────────────────────
    /// Push a constant from the constant pool
    /// Operand: u16 (constant index)
    Constant,

    /// Push nil
    Nil,
    /// Push true
    True,
    /// Push false
    False,

    /// Pop top of stack (discard)
    Pop,

    // ── Local Variables ─────────────────────────────────
    /// Read local variable
    /// Operand: u16 (stack slot)
    GetLocal,

    /// Set local variable
    /// Operand: u16 (stack slot)
    SetLocal,

    /// Define a local variable (marks slot as initialized)
    DefineLocal,

    // ── Global Variables ────────────────────────────────
    /// Read global variable
    /// Operand: u16 (name constant index)
    GetGlobal,

    /// Set global variable
    /// Operand: u16 (name constant index)
    SetGlobal,

    /// Define global variable
    /// Operand: u16 (name constant index)
    DefineGlobal,

    // ── Arithmetic ──────────────────────────────────────
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Negate,

    // ── Comparison ──────────────────────────────────────
    Equal,
    NotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // ── Logic ───────────────────────────────────────────
    Not,
    And,
    Or,

    // ── Strings ─────────────────────────────────────────
    /// Concatenate top N strings on stack
    /// Operand: u8 (count of parts)
    Concat,

    // ── Collections ─────────────────────────────────────
    /// Build a list from top N values on stack
    /// Operand: u16 (element count)
    BuildList,

    /// Build a map from top N key-value pairs
    /// Operand: u16 (pair count)
    BuildMap,

    /// Index into a collection (list[i] or map[k])
    Index,

    /// Set index (list[i] = v or map[k] = v)
    SetIndex,

    // ── Control Flow ────────────────────────────────────
    /// Unconditional jump
    /// Operand: u16 (offset)
    Jump,

    /// Jump if top of stack is falsy
    /// Operand: u16 (offset)
    JumpIfFalse,

    /// Jump if top of stack is truthy
    /// Operand: u16 (offset)
    JumpIfTrue,

    /// Jump backward (for loops)
    /// Operand: u16 (offset)
    Loop,

    // ── Functions ───────────────────────────────────────
    /// Call a function
    /// Operand: u8 (argument count)
    Call,

    /// Return from function
    Return,

    /// Create a closure
    /// Operand: u16 (function constant index)
    Closure,

    // ── Structs ─────────────────────────────────────────
    /// Create a struct instance
    /// Operand: u16 (name constant index), u8 (field count)
    CreateStruct,

    /// Get field from struct
    /// Operand: u16 (field name constant index)
    GetField,

    /// Set field on struct
    /// Operand: u16 (field name constant index)
    SetField,

    // ── Methods ─────────────────────────────────────────
    /// Call method on value
    /// Operand: u16 (method name constant index), u8 (arg count)
    CallMethod,

    // ── Built-in Operations ─────────────────────────────
    /// Print text (println)
    Print,

    /// Visual show
    Show,

    // ── Iteration ───────────────────────────────────────
    /// Set up iterator from iterable on stack
    GetIterator,

    /// Advance iterator, push next value or jump if done
    /// Operand: u16 (jump offset if done)
    IteratorNext,

    // ── Range ───────────────────────────────────────────
    /// Build range from two values on stack
    /// Operand: u8 (0 = exclusive, 1 = inclusive)
    BuildRange,

    // ── Pipeline ────────────────────────────────────────
    /// Pipeline: call function with value as first arg
    /// Same as Call but reorders stack
    PipeCall,

    // ── Module ──────────────────────────────────────────
    /// Import module
    /// Operand: u16 (module name constant index)
    Import,

    // ── Error Handling ──────────────────────────────────
    /// Throw an error
    Throw,

    /// Set up catch handler
    /// Operand: u16 (jump offset to catch block)
    TryCatch,

    /// End of try block
    EndTry,

    // ── Special ─────────────────────────────────────────
    /// Duplicate top of stack
    Dup,

    /// Swap top two values on stack
    Swap,

    /// Halt execution
    Halt,
}