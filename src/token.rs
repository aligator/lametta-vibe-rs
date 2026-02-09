#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Ident(String),
    Number(String),
    String(String),
    Char(char),
    Keyword(Keyword),
    Symbol(Symbol),
    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Keyword {
    Fun,
    Def,
    As,
    Enum,
    Struct,
    MethodMap,
    If,
    Else,
    For,
    While,
    Until,
    Do,
    Match,
    With,
    Return,
    Break,
    Continue,
    Let,
    Auto,
    Any,
    Open,
    None,
    Export,
    Public,
    Protected,
    Private,
    Native,
    Copy,
    Ref,
    Const,
    Move,
    Is,
    AsKw,
    Or,
    New,
    TypeOf,
    True,
    False,
    Include,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Symbol {
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Semicolon,
    Dot,
    Hash,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Amp,
    Pipe,
    Caret,
    Tilde,
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
    Ne,
    Assign,
    Shl,
    Shr,
    UShr,
    And,
    Or,
    Not,
    Question,
    Exclam,
    Arrow,         // ->
    Ellipsis,      // ...
    At,            // @
    StreamForEach, // ::
    StreamFilter,  // ::?
    StreamReduce,  // ::%
    StreamFlatten, // ::_
    StreamGroup,   // ::[
    PipeOp,        // |>
}
