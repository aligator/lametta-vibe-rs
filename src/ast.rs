use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Type {
    Primitive(PrimitiveType),
    Array(Box<Type>, usize),
    Vector(Box<Type>),
    List(Box<Type>),
    Set(Box<Type>),
    Dict(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
    Struct(String),
    MethodMap(String),
    Optional(Box<Type>),
    Expect(Box<Type>),
    Address,
    String,
    Any,
    Auto,
    Enum(String),
    Variant(Vec<Type>),
    Handle,
    Function(Vec<Type>, Vec<Type>),
    Named(String),
}

#[derive(Debug, Clone)]
pub enum PrimitiveType {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    U64,
    I64,
    U128,
    I128,
    UInt,
    Int,
    F32,
    F64,
    F128,
    Float,
    C32,
    C64,
    C128,
    Complex,
    Bool,
}

#[derive(Debug, Clone)]
pub enum MemoryModifier {
    Copy,
    Ref,
    Const,
    Move,
}

#[derive(Debug, Clone)]
pub struct VariableDecl {
    pub name: String,
    pub typ: Type,
    pub modifier: Option<MemoryModifier>,
    pub initializer: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub generics: Vec<Generic>,
    pub parameters: Vec<Parameter>,
    pub vararg: Option<Parameter>,
    pub returns: Vec<Parameter>,
    pub body: Statement,
    pub raw_body: Option<String>,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub typ: Type,
}

#[derive(Debug, Clone)]
pub enum TypeDef {
    Alias(String, Type),
    Struct {
        name: String,
        fields: Vec<StructField>,
    },
    MethodMap {
        name: String,
        binds: Vec<Type>,
        methods: Vec<Function>,
    },
}

#[derive(Debug, Clone)]
pub struct Generic {
    pub name: String,
    pub constraints: Vec<Constraint>,
}

#[derive(Debug, Clone)]
pub enum Constraint {
    FixedSized,
    DynamicSized,
    Signed,
    Unsigned,
    Integer,
    Float,
    Complex,
    Iterable(Box<Type>),
    Castable(Box<Type>),
    Viewable(Box<Type>),
    Composed(Box<Type>),
    Extends(String),
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub modifier: MemoryModifier,
    pub typ: Type,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Attribute {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Block(Vec<Statement>),
    Expr(Expr),
    VariableDecl(VariableDecl),
    If(Expr, Box<Statement>, Option<Box<Statement>>),
    For(String, Type, Option<MemoryModifier>, Expr, Box<Statement>),
    While(Expr, Box<Statement>),
    Until(Expr, Box<Statement>),
    DoWhile(Box<Statement>, Expr),
    DoUntil(Box<Statement>, Expr),
    Return(Option<Expr>),
    Match(MatchStmt),
    Break,
    Continue,
    Empty,
}

#[derive(Debug, Clone)]
pub struct MatchStmt {
    pub expr: Option<(Expr, String)>,
    pub cases: Vec<MatchCase>,
}

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub pattern: MatchPattern,
    pub body: Expr,
}

#[derive(Debug, Clone)]
pub enum MatchPattern {
    Test(Expr),
    TypeCheck(String, Option<String>),
    Wildcard,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Literal),
    Identifier(String),
    BinaryOp(Box<Expr>, BinaryOp, Box<Expr>),
    UnaryOp(UnaryOp, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Member(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Range(Box<Expr>, Box<Expr>, Box<Expr>), // start, end, step
    Cast(Box<Expr>, Type),
    ViewAs(Box<Expr>, Type),
    Bind(Box<Expr>, Type),
    Lambda(Vec<Parameter>, Vec<Parameter>, Box<Statement>),
    Tuple(Vec<Expr>),
    Array(Vec<Expr>),
    Vector(Vec<Expr>, Option<Type>),
    List(Vec<Expr>, Option<Type>),
    Set(Vec<Expr>, Option<Type>),
    Dict(Vec<(Expr, Expr)>, Option<(Type, Type)>),
    Struct(String, HashMap<String, Expr>),
    IfExpr(Box<Expr>, Box<Expr>, Box<Expr>),
    Stream(Box<Expr>, StreamOp, Box<Expr>),
    Pipe(Box<Expr>, Box<Expr>),
    Group(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Is(Box<Expr>, Type),
    As(Box<Expr>, Type, String),
    TypeOf(Box<Expr>),
    New(String, Vec<Expr>),
    Length(Box<Expr>),
}

#[derive(Debug, Clone)]
pub enum Literal {
    Int(i128, String), // value, original string
    Float(f64, String),
    Bool(bool),
    String(String),
    Char(char),
    None,
    Unit,
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    UShr,
    And,
    Or,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Concat,
    Repeat,
    Assign,
    Member,
    StreamForEach,
    StreamFilter,
    StreamReduce,
    StreamFlatten,
    StreamGroup,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Not,
    Neg,
    BitNot,
    Length,
    Deref,
}

#[derive(Debug, Clone)]
pub enum StreamOp {
    ForEach, // ::
    Filter,  // ::?
    Reduce,  // ::%
    Flatten, // ::_
    Group,   // ::[ ]
}
