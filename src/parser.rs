use crate::ast::*;
use crate::token::{Keyword, Symbol, Token};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn peek(&self) -> &Token {
        if self.position < self.tokens.len() {
            &self.tokens[self.position]
        } else {
            &Token::EOF
        }
    }

    fn consume(&mut self) -> Token {
        if self.position < self.tokens.len() {
            let token = self.tokens[self.position].clone();
            self.position += 1;
            token
        } else {
            Token::EOF
        }
    }

    fn peek_n(&self, offset: usize) -> &Token {
        self.tokens
            .get(self.position + offset)
            .unwrap_or(&Token::EOF)
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        let token = self.consume();
        if token == *expected {
            Ok(())
        } else {
            Err(format!("Expected {:?}, got {:?}", expected, token))
        }
    }

    fn parse_memory_modifier(&mut self) -> MemoryModifier {
        if let Token::Keyword(kw) = self.peek() {
            match kw {
                Keyword::Copy => {
                    self.consume();
                    MemoryModifier::Copy
                }
                Keyword::Ref => {
                    self.consume();
                    MemoryModifier::Ref
                }
                Keyword::Const => {
                    self.consume();
                    MemoryModifier::Const
                }
                Keyword::Move => {
                    self.consume();
                    MemoryModifier::Move
                }
                _ => MemoryModifier::Copy,
            }
        } else {
            MemoryModifier::Copy
        }
    }

    fn parse_parameter_decl(&mut self, allow_vararg: bool) -> Result<(Parameter, bool), String> {
        let modifier = self.parse_memory_modifier();

        let (typ, name) = if matches!(self.peek(), Token::Ident(_))
            && self.peek_n(1) == &Token::Symbol(Symbol::Colon)
        {
            // name: type
            let name = if let Token::Ident(name) = self.consume() {
                name
            } else {
                unreachable!()
            };
            self.expect(&Token::Symbol(Symbol::Colon))?;
            let typ = self.parse_type()?;
            (typ, name)
        } else {
            // type name
            let param_type = self.parse_type()?;
            let param_name = if let Token::Ident(name) = self.consume() {
                name
            } else {
                return Err("Expected parameter name".to_string());
            };
            (param_type, param_name)
        };

        let is_vararg = if allow_vararg && self.peek() == &Token::Symbol(Symbol::Ellipsis) {
            self.consume();
            true
        } else {
            false
        };

        Ok((
            Parameter {
                modifier,
                typ,
                name,
            },
            is_vararg,
        ))
    }

    fn parse_type_suffixes(&mut self, mut typ: Type) -> Type {
        loop {
            match self.peek() {
                Token::Symbol(Symbol::Question) => {
                    self.consume();
                    typ = Type::Optional(Box::new(typ));
                }
                Token::Symbol(Symbol::Exclam) | Token::Symbol(Symbol::Not) => {
                    self.consume();
                    typ = Type::Expect(Box::new(typ));
                }
                _ => break,
            }
        }
        typ
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        match self.peek() {
            Token::Ident(_) => {
                let name = if let Token::Ident(name) = self.consume() {
                    name
                } else {
                    unreachable!()
                };

                let base = match name.as_str() {
                    "u8" => Type::Primitive(PrimitiveType::U8),
                    "i8" => Type::Primitive(PrimitiveType::I8),
                    "u16" => Type::Primitive(PrimitiveType::U16),
                    "i16" => Type::Primitive(PrimitiveType::I16),
                    "u32" => Type::Primitive(PrimitiveType::U32),
                    "i32" => Type::Primitive(PrimitiveType::I32),
                    "u64" => Type::Primitive(PrimitiveType::U64),
                    "i64" => Type::Primitive(PrimitiveType::I64),
                    "u128" => Type::Primitive(PrimitiveType::U128),
                    "i128" => Type::Primitive(PrimitiveType::I128),
                    "uint" => Type::Primitive(PrimitiveType::UInt),
                    "int" => Type::Primitive(PrimitiveType::Int),
                    "f32" => Type::Primitive(PrimitiveType::F32),
                    "f64" => Type::Primitive(PrimitiveType::F64),
                    "f128" => Type::Primitive(PrimitiveType::F128),
                    "float" => Type::Primitive(PrimitiveType::Float),
                    "c32" => Type::Primitive(PrimitiveType::C32),
                    "c64" => Type::Primitive(PrimitiveType::C64),
                    "c128" => Type::Primitive(PrimitiveType::C128),
                    "complex" => Type::Primitive(PrimitiveType::Complex),
                    "bool" => Type::Primitive(PrimitiveType::Bool),
                    "str" => Type::String,
                    "address" => Type::Address,
                    "handle" => Type::Handle,
                    "vec" => {
                        self.expect(&Token::Symbol(Symbol::Lt))?;
                        let elem = self.parse_type()?;
                        self.expect(&Token::Symbol(Symbol::Gt))?;
                        Type::Vector(Box::new(elem))
                    }
                    "list" => {
                        self.expect(&Token::Symbol(Symbol::Lt))?;
                        let elem = self.parse_type()?;
                        self.expect(&Token::Symbol(Symbol::Gt))?;
                        Type::List(Box::new(elem))
                    }
                    "set" => {
                        self.expect(&Token::Symbol(Symbol::Lt))?;
                        let elem = self.parse_type()?;
                        self.expect(&Token::Symbol(Symbol::Gt))?;
                        Type::Set(Box::new(elem))
                    }
                    "dict" => {
                        self.expect(&Token::Symbol(Symbol::Lt))?;
                        let key = self.parse_type()?;
                        self.expect(&Token::Symbol(Symbol::Comma))?;
                        let val = self.parse_type()?;
                        self.expect(&Token::Symbol(Symbol::Gt))?;
                        Type::Dict(Box::new(key), Box::new(val))
                    }
                    _ => Type::Named(name),
                };
                Ok(self.parse_type_suffixes(base))
            }
            Token::Keyword(Keyword::Any) => {
                self.consume();
                Ok(self.parse_type_suffixes(Type::Any))
            }
            Token::Keyword(Keyword::Auto) => {
                self.consume();
                Ok(self.parse_type_suffixes(Type::Auto))
            }
            Token::Keyword(Keyword::Fun) => {
                self.consume(); // consume 'fun'
                self.expect(&Token::Symbol(Symbol::LParen))?;

                let mut params = Vec::new();
                while self.peek() != &Token::Symbol(Symbol::RParen) {
                    let param_type = self.parse_type()?;
                    params.push(param_type);

                    if self.peek() == &Token::Symbol(Symbol::Comma) {
                        self.consume();
                    } else {
                        break;
                    }
                }

                self.expect(&Token::Symbol(Symbol::RParen))?;

                let mut returns = Vec::new();
                if self.peek() == &Token::Symbol(Symbol::Arrow) {
                    self.consume();
                    self.expect(&Token::Symbol(Symbol::LParen))?;

                    while self.peek() != &Token::Symbol(Symbol::RParen) {
                        let return_type = self.parse_type()?;
                        returns.push(return_type);

                        if self.peek() == &Token::Symbol(Symbol::Comma) {
                            self.consume();
                        } else {
                            break;
                        }
                    }

                    self.expect(&Token::Symbol(Symbol::RParen))?;
                }

                Ok(self.parse_type_suffixes(Type::Function(params, returns)))
            }
            Token::Symbol(Symbol::LBracket) => {
                self.consume(); // consume '['
                let element_type = self.parse_type()?;

                if self.peek() == &Token::Symbol(Symbol::Semicolon) {
                    self.consume(); // consume ';'
                    let size = self.parse_expression()?;
                    // Simplified: assume size is a numeric literal
                    let size_val = if let Expr::Literal(Literal::Int(val, _)) = size {
                        val as usize
                    } else {
                        return Err("Array size must be constant".to_string());
                    };
                    self.expect(&Token::Symbol(Symbol::RBracket))?;
                    Ok(self.parse_type_suffixes(Type::Array(Box::new(element_type), size_val)))
                } else {
                    self.expect(&Token::Symbol(Symbol::RBracket))?;
                    Ok(self.parse_type_suffixes(Type::Vector(Box::new(element_type))))
                }
            }
            Token::Keyword(Keyword::Enum) => {
                self.consume(); // consume 'enum'
                if let Token::Ident(name) = self.consume() {
                    Ok(self.parse_type_suffixes(Type::Enum(name)))
                } else {
                    Err("Expected enum name".to_string())
                }
            }
            _ => Err(format!("Unexpected token in type: {:?}", self.peek())),
        }
    }

    fn parse_function_signature_after_fun(&mut self) -> Result<Function, String> {
        let name = match self.consume() {
            Token::Ident(name) => name,
            Token::Keyword(Keyword::New) => "new".to_string(),
            _ => return Err("Expected function name".to_string()),
        };

        self.expect(&Token::Symbol(Symbol::LParen))?;
        let mut parameters = Vec::new();
        let mut vararg = None;
        while self.peek() != &Token::Symbol(Symbol::RParen) {
            let (param, is_vararg) = self.parse_parameter_decl(true)?;
            if is_vararg {
                vararg = Some(param);
                if self.peek() == &Token::Symbol(Symbol::Comma) {
                    return Err("Vararg parameter must be the last input parameter".to_string());
                }
                break;
            }
            parameters.push(param);

            if self.peek() == &Token::Symbol(Symbol::Comma) {
                self.consume();
            } else {
                break;
            }
        }
        self.expect(&Token::Symbol(Symbol::RParen))?;

        let mut returns = Vec::new();
        if self.peek() == &Token::Symbol(Symbol::Arrow) {
            self.consume();
            self.expect(&Token::Symbol(Symbol::LParen))?;
            while self.peek() != &Token::Symbol(Symbol::RParen) {
                let (param, is_vararg) = self.parse_parameter_decl(false)?;
                if is_vararg {
                    return Err("Return parameters can not be vararg".to_string());
                }
                returns.push(param);

                if self.peek() == &Token::Symbol(Symbol::Comma) {
                    self.consume();
                } else {
                    break;
                }
            }
            self.expect(&Token::Symbol(Symbol::RParen))?;
        }

        Ok(Function {
            name,
            generics: Vec::new(),
            parameters,
            vararg,
            returns,
            body: Statement::Empty,
            raw_body: None,
            attributes: Vec::new(),
        })
    }

    fn token_to_source(token: &Token) -> String {
        match token {
            Token::Ident(s) => s.clone(),
            Token::Number(s) => s.clone(),
            Token::String(s) => format!("\"{}\"", s),
            Token::Char(c) => format!("'{}'", c),
            Token::Keyword(k) => match k {
                Keyword::Fun => "fun",
                Keyword::Def => "def",
                Keyword::As => "as",
                Keyword::Enum => "enum",
                Keyword::Struct => "struct",
                Keyword::MethodMap => "methodmap",
                Keyword::If => "if",
                Keyword::Else => "else",
                Keyword::For => "for",
                Keyword::While => "while",
                Keyword::Until => "until",
                Keyword::Do => "do",
                Keyword::Match => "match",
                Keyword::With => "with",
                Keyword::Return => "return",
                Keyword::Break => "break",
                Keyword::Continue => "continue",
                Keyword::Let => "let",
                Keyword::Auto => "auto",
                Keyword::Any => "any",
                Keyword::Open => "open",
                Keyword::None => "none",
                Keyword::Export => "export",
                Keyword::Public => "public",
                Keyword::Protected => "protected",
                Keyword::Private => "private",
                Keyword::Native => "native",
                Keyword::Copy => "copy",
                Keyword::Ref => "ref",
                Keyword::Const => "const",
                Keyword::Move => "move",
                Keyword::Is => "is",
                Keyword::AsKw => "as",
                Keyword::Or => "or",
                Keyword::New => "new",
                Keyword::TypeOf => "typeof",
                Keyword::True => "true",
                Keyword::False => "false",
                Keyword::Include => "include",
            }
            .to_string(),
            Token::Symbol(s) => match s {
                Symbol::LParen => "(",
                Symbol::RParen => ")",
                Symbol::LBrace => "{",
                Symbol::RBrace => "}",
                Symbol::LBracket => "[",
                Symbol::RBracket => "]",
                Symbol::Comma => ",",
                Symbol::Colon => ":",
                Symbol::Semicolon => ";",
                Symbol::Dot => ".",
                Symbol::Hash => "#",
                Symbol::Plus => "+",
                Symbol::Minus => "-",
                Symbol::Star => "*",
                Symbol::Slash => "/",
                Symbol::Percent => "%",
                Symbol::Amp => "&",
                Symbol::Pipe => "|",
                Symbol::Caret => "^",
                Symbol::Tilde => "~",
                Symbol::Lt => "<",
                Symbol::Gt => ">",
                Symbol::Le => "<=",
                Symbol::Ge => ">=",
                Symbol::Eq => "==",
                Symbol::Ne => "!=",
                Symbol::Assign => "=",
                Symbol::Shl => "<<",
                Symbol::Shr => ">>",
                Symbol::UShr => ">>>",
                Symbol::And => "&&",
                Symbol::Or => "||",
                Symbol::Not => "!",
                Symbol::Question => "?",
                Symbol::Exclam => "!",
                Symbol::Arrow => "->",
                Symbol::Ellipsis => "...",
                Symbol::At => "@",
                Symbol::StreamForEach => "::",
                Symbol::StreamFilter => "::?",
                Symbol::StreamReduce => "::%",
                Symbol::StreamFlatten => "::_",
                Symbol::StreamGroup => "::[",
                Symbol::PipeOp => "|>",
            }
            .to_string(),
            Token::EOF => String::new(),
        }
    }

    fn capture_function_body(&mut self) -> Result<String, String> {
        match self.peek() {
            Token::Symbol(Symbol::LBrace) => {
                let mut body = String::new();
                let mut depth = 0usize;
                loop {
                    let token = self.consume();
                    match token {
                        Token::Symbol(Symbol::LBrace) => {
                            depth += 1;
                            body.push_str("{ ");
                        }
                        Token::Symbol(Symbol::RBrace) => {
                            body.push_str("} ");
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                break;
                            }
                        }
                        Token::EOF => return Err("Unterminated function body".to_string()),
                        _ => {
                            body.push_str(&Self::token_to_source(&token));
                            body.push(' ');
                        }
                    }
                }
                Ok(body.trim().to_string())
            }
            Token::Symbol(Symbol::Colon) => {
                self.consume();
                let mut paren_depth = 0usize;
                let mut bracket_depth = 0usize;
                let mut brace_depth = 0usize;
                let mut body = String::new();
                loop {
                    if paren_depth == 0
                        && bracket_depth == 0
                        && brace_depth == 0
                        && (self.peek() == &Token::Keyword(Keyword::Fun)
                            || self.peek() == &Token::Symbol(Symbol::RBrace))
                    {
                        break;
                    }

                    let token = self.consume();
                    body.push_str(&Self::token_to_source(&token));
                    body.push(' ');
                    match token {
                        Token::Symbol(Symbol::LParen) => paren_depth += 1,
                        Token::Symbol(Symbol::RParen) => {
                            paren_depth = paren_depth.saturating_sub(1);
                        }
                        Token::Symbol(Symbol::LBracket) => bracket_depth += 1,
                        Token::Symbol(Symbol::RBracket) => {
                            bracket_depth = bracket_depth.saturating_sub(1);
                        }
                        Token::Symbol(Symbol::LBrace) => brace_depth += 1,
                        Token::Symbol(Symbol::RBrace) => {
                            if brace_depth == 0 && paren_depth == 0 && bracket_depth == 0 {
                                break;
                            }
                            brace_depth = brace_depth.saturating_sub(1);
                        }
                        Token::EOF => break,
                        _ => {}
                    }
                }
                Ok(body.trim().to_string())
            }
            _ => Ok(String::new()),
        }
    }

    fn parse_struct_fields(&mut self) -> Result<Vec<StructField>, String> {
        let mut fields = Vec::new();
        self.expect(&Token::Symbol(Symbol::LBrace))?;
        while self.peek() != &Token::Symbol(Symbol::RBrace) {
            let typ = self.parse_type()?;
            let name = if let Token::Ident(name) = self.consume() {
                name
            } else {
                return Err("Expected struct field name".to_string());
            };
            fields.push(StructField { name, typ });

            if self.peek() == &Token::Symbol(Symbol::Semicolon) {
                self.consume();
            }
        }
        self.expect(&Token::Symbol(Symbol::RBrace))?;
        Ok(fields)
    }

    fn parse_methodmap_methods(&mut self) -> Result<Vec<Function>, String> {
        let mut methods = Vec::new();
        self.expect(&Token::Symbol(Symbol::LBrace))?;
        while self.peek() != &Token::Symbol(Symbol::RBrace) {
            if self.peek() == &Token::Keyword(Keyword::Fun) {
                self.consume();
                let mut method = self.parse_function_signature_after_fun()?;
                method.raw_body = Some(self.capture_function_body()?);
                methods.push(method);
            } else {
                self.consume();
            }
        }
        self.expect(&Token::Symbol(Symbol::RBrace))?;
        Ok(methods)
    }

    fn parse_expression(&mut self) -> Result<Expr, String> {
        self.parse_assignment_expression()
    }

    fn parse_assignment_expression(&mut self) -> Result<Expr, String> {
        let left = self.parse_pipe_expression()?;
        if self.peek() == &Token::Symbol(Symbol::Assign) {
            self.consume(); // consume '='
            let right = self.parse_assignment_expression()?;
            Ok(Expr::BinaryOp(
                Box::new(left),
                BinaryOp::Assign,
                Box::new(right),
            ))
        } else {
            Ok(left)
        }
    }

    fn parse_pipe_expression(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_or_expression()?;
        while self.peek() == &Token::Symbol(Symbol::PipeOp) {
            self.consume(); // consume '|>'
            let right = self.parse_or_expression()?;
            left = Expr::Pipe(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_or_expression(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and_expression()?;

        while self.peek() == &Token::Keyword(Keyword::Or) {
            self.consume(); // consume 'or'
            let right = self.parse_and_expression()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_and_expression(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_comparison()?;

        while self.peek() == &Token::Symbol(Symbol::And) {
            self.consume(); // consume '&&'
            let right = self.parse_comparison()?;
            left = Expr::BinaryOp(Box::new(left), BinaryOp::And, Box::new(right));
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;

        while let Token::Symbol(sym) = self.peek() {
            let op = match sym {
                Symbol::Eq => BinaryOp::Eq,
                Symbol::Ne => BinaryOp::Ne,
                Symbol::Lt => BinaryOp::Lt,
                Symbol::Le => BinaryOp::Le,
                Symbol::Gt => BinaryOp::Gt,
                Symbol::Ge => BinaryOp::Ge,
                _ => break,
            };

            self.consume(); // consume operator
            let right = self.parse_term()?;
            left = Expr::BinaryOp(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;

        while let Token::Symbol(sym) = self.peek() {
            let op = match sym {
                Symbol::Plus => BinaryOp::Add,
                Symbol::Minus => BinaryOp::Sub,
                _ => break,
            };

            self.consume(); // consume operator
            let right = self.parse_factor()?;
            left = Expr::BinaryOp(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;

        while let Token::Symbol(sym) = self.peek() {
            let op = match sym {
                Symbol::Star => BinaryOp::Mul,
                Symbol::Slash => BinaryOp::Div,
                Symbol::Percent => BinaryOp::Mod,
                _ => break,
            };

            self.consume(); // consume operator
            let right = self.parse_unary()?;
            left = Expr::BinaryOp(Box::new(left), op, Box::new(right));
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if let Token::Symbol(sym) = self.peek() {
            match sym {
                Symbol::Not => {
                    self.consume(); // consume '!'
                    return Ok(Expr::UnaryOp(UnaryOp::Not, Box::new(self.parse_unary()?)));
                }
                Symbol::Minus => {
                    self.consume(); // consume '-'
                    return Ok(Expr::UnaryOp(UnaryOp::Neg, Box::new(self.parse_unary()?)));
                }
                Symbol::Tilde => {
                    self.consume(); // consume '~'
                    return Ok(Expr::UnaryOp(
                        UnaryOp::BitNot,
                        Box::new(self.parse_unary()?),
                    ));
                }
                Symbol::Hash => {
                    self.consume(); // consume '#'
                    return Ok(Expr::Length(Box::new(self.parse_unary()?)));
                }
                _ => (),
            }
        }

        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.peek() == &Token::Symbol(Symbol::LParen) {
                self.consume(); // consume '('
                let mut args = Vec::new();
                if self.peek() != &Token::Symbol(Symbol::RParen) {
                    args.push(self.parse_expression()?);
                    while self.peek() == &Token::Symbol(Symbol::Comma) {
                        self.consume(); // consume ','
                        args.push(self.parse_expression()?);
                    }
                }
                self.expect(&Token::Symbol(Symbol::RParen))?;
                expr = Expr::Call(Box::new(expr), args);
                continue;
            }
            if self.peek() == &Token::Symbol(Symbol::Dot) {
                self.consume(); // consume '.'
                let member = match self.consume() {
                    Token::Ident(name) => name,
                    Token::Keyword(Keyword::New) => "new".to_string(),
                    _ => return Err("Expected member name after '.'".to_string()),
                };
                expr = Expr::Member(Box::new(expr), member);
                continue;
            }
            break;
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Token::Number(_) => {
                let num_str = if let Token::Number(num) = self.consume() {
                    num
                } else {
                    unreachable!()
                };

                if num_str.contains('.') {
                    let value = num_str
                        .parse()
                        .map_err(|_| format!("Invalid floating-point literal: {}", num_str))?;
                    Ok(Expr::Literal(Literal::Float(value, num_str)))
                } else {
                    let value = num_str
                        .parse()
                        .map_err(|_| format!("Invalid integer literal: {}", num_str))?;
                    Ok(Expr::Literal(Literal::Int(value, num_str)))
                }
            }
            Token::String(_) => {
                let s = if let Token::String(s) = self.consume() {
                    s
                } else {
                    unreachable!()
                };
                Ok(Expr::Literal(Literal::String(s)))
            }
            Token::Char(_) => {
                let c = if let Token::Char(c) = self.consume() {
                    c
                } else {
                    unreachable!()
                };
                Ok(Expr::Literal(Literal::Char(c)))
            }
            Token::Keyword(Keyword::True) => {
                self.consume();
                Ok(Expr::Literal(Literal::Bool(true)))
            }
            Token::Keyword(Keyword::False) => {
                self.consume();
                Ok(Expr::Literal(Literal::Bool(false)))
            }
            Token::Keyword(Keyword::None) => {
                self.consume();
                Ok(Expr::Literal(Literal::None))
            }
            Token::Ident(_) => {
                let name = if let Token::Ident(name) = self.consume() {
                    name
                } else {
                    unreachable!()
                };
                Ok(Expr::Identifier(name))
            }
            Token::Symbol(Symbol::LParen) => {
                self.consume(); // consume '('
                let expr = self.parse_expression()?;

                if self.peek() == &Token::Symbol(Symbol::RParen) {
                    self.consume(); // consume ')'
                    Ok(expr)
                } else {
                    // Tuple
                    let mut elements = vec![expr];

                    while self.peek() == &Token::Symbol(Symbol::Comma) {
                        self.consume(); // consume ','
                        if self.peek() == &Token::Symbol(Symbol::RParen) {
                            break;
                        }
                        elements.push(self.parse_expression()?);
                    }

                    self.expect(&Token::Symbol(Symbol::RParen))?;

                    if elements.len() == 1 {
                        Ok(elements[0].clone())
                    } else {
                        Ok(Expr::Tuple(elements))
                    }
                }
            }
            Token::Symbol(Symbol::LBracket) => {
                self.consume(); // consume '['
                let mut elements = Vec::new();

                if self.peek() != &Token::Symbol(Symbol::RBracket) {
                    elements.push(self.parse_expression()?);

                    while self.peek() == &Token::Symbol(Symbol::Comma) {
                        self.consume(); // consume ','
                        if self.peek() == &Token::Symbol(Symbol::RBracket) {
                            break;
                        }
                        elements.push(self.parse_expression()?);
                    }
                }

                self.expect(&Token::Symbol(Symbol::RBracket))?;
                Ok(Expr::Array(elements))
            }
            Token::Symbol(Symbol::LBrace) => {
                self.consume(); // consume '{'
                let expr = self.parse_expression()?;
                self.expect(&Token::Symbol(Symbol::RBrace))?;
                Ok(expr)
            }
            _ => Err(format!("Unexpected token in expression: {:?}", self.peek())),
        }
    }

    fn parse_function(&mut self) -> Result<Function, String> {
        self.expect(&Token::Keyword(Keyword::Fun))?;

        let name = if let Token::Ident(name) = self.consume() {
            name
        } else {
            return Err("Expected function name".to_string());
        };

        // Parse generics (simplified)
        let generics = Vec::new();

        self.expect(&Token::Symbol(Symbol::LParen))?;

        let mut parameters = Vec::new();
        let mut vararg = None;
        while self.peek() != &Token::Symbol(Symbol::RParen) {
            let (param, is_vararg) = self.parse_parameter_decl(true)?;
            if is_vararg {
                vararg = Some(param);
                if self.peek() == &Token::Symbol(Symbol::Comma) {
                    return Err("Vararg parameter must be the last input parameter".to_string());
                }
                break;
            }
            parameters.push(param);

            if self.peek() == &Token::Symbol(Symbol::Comma) {
                self.consume();
            } else {
                break;
            }
        }

        self.expect(&Token::Symbol(Symbol::RParen))?;

        let mut returns = Vec::new();
        if self.peek() == &Token::Symbol(Symbol::Arrow) {
            self.consume(); // consume '->'
            self.expect(&Token::Symbol(Symbol::LParen))?;

            while self.peek() != &Token::Symbol(Symbol::RParen) {
                let (param, is_vararg) = self.parse_parameter_decl(false)?;
                if is_vararg {
                    return Err("Return parameters can not be vararg".to_string());
                }
                returns.push(param);

                if self.peek() == &Token::Symbol(Symbol::Comma) {
                    self.consume();
                } else {
                    break;
                }
            }

            self.expect(&Token::Symbol(Symbol::RParen))?;
        }

        let body = self.parse_statement()?;

        Ok(Function {
            name,
            generics,
            parameters,
            vararg,
            returns,
            body,
            raw_body: None,
            attributes: Vec::new(),
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        match self.peek() {
            Token::Keyword(Keyword::Let) => {
                self.consume(); // consume 'let'

                let (typ, name) = if matches!(self.peek(), Token::Ident(_))
                    && self.peek_n(1) == &Token::Symbol(Symbol::Colon)
                {
                    // let name: type = expr;
                    let name = if let Token::Ident(name) = self.consume() {
                        name
                    } else {
                        unreachable!()
                    };
                    self.expect(&Token::Symbol(Symbol::Colon))?;
                    let typ = self.parse_type()?;
                    (typ, name)
                } else {
                    // let type name = expr;
                    let typ = self.parse_type()?;
                    let name = if let Token::Ident(name) = self.consume() {
                        name
                    } else {
                        return Err("Expected variable name".to_string());
                    };
                    (typ, name)
                };

                let initializer = if self.peek() == &Token::Symbol(Symbol::Assign) {
                    self.consume(); // consume '='
                    Some(self.parse_expression()?)
                } else {
                    None
                };

                self.expect(&Token::Symbol(Symbol::Semicolon))?;

                Ok(Statement::VariableDecl(VariableDecl {
                    name,
                    typ,
                    modifier: None,
                    initializer,
                }))
            }
            Token::Keyword(Keyword::If) => {
                self.consume(); // consume 'if'
                let cond = self.parse_expression()?;
                let then = match self.peek() {
                    Token::Symbol(Symbol::Colon) => {
                        self.consume();
                        if self.peek() == &Token::Symbol(Symbol::LBrace) {
                            return Err("Invalid 'if' syntax: use either 'if cond { ... }' or 'if cond: statement'".to_string());
                        }
                        Box::new(self.parse_statement()?)
                    }
                    Token::Symbol(Symbol::LBrace) => Box::new(self.parse_statement()?),
                    tok => {
                        return Err(format!(
                            "Expected '{{' for block-if or ':' for single-statement if, got {:?}",
                            tok
                        ));
                    }
                };

                let els = if self.peek() == &Token::Keyword(Keyword::Else) {
                    self.consume(); // consume 'else'
                    if self.peek() != &Token::Symbol(Symbol::LBrace) {
                        return Err(format!("Expected '{{' after else, got {:?}", self.peek()));
                    }
                    Some(Box::new(self.parse_statement()?))
                } else {
                    None
                };

                Ok(Statement::If(cond, then, els))
            }
            Token::Keyword(Keyword::For) => {
                self.consume(); // consume 'for'
                let modifier = Some(self.parse_memory_modifier());

                let (typ, var_name) = match self.peek().clone() {
                    Token::Keyword(Keyword::Auto) | Token::Keyword(Keyword::Any) => {
                        let typ = self.parse_type()?;
                        let name = if let Token::Ident(name) = self.consume() {
                            name
                        } else {
                            return Err("Expected loop variable name".to_string());
                        };
                        (typ, name)
                    }
                    Token::Ident(name) => {
                        if let Token::Ident(in_kw) = self.peek_n(1).clone() {
                            if in_kw == "in" {
                                self.consume();
                                (Type::Auto, name)
                            } else {
                                let typ = self.parse_type()?;
                                let name = if let Token::Ident(name) = self.consume() {
                                    name
                                } else {
                                    return Err("Expected loop variable name".to_string());
                                };
                                (typ, name)
                            }
                        } else {
                            let typ = self.parse_type()?;
                            let name = if let Token::Ident(name) = self.consume() {
                                name
                            } else {
                                return Err("Expected loop variable name".to_string());
                            };
                            (typ, name)
                        }
                    }
                    _ => return Err("Expected loop variable declaration".to_string()),
                };

                match self.consume() {
                    Token::Ident(s) if s == "in" => {}
                    tok => return Err(format!("Expected 'in' in for-loop, got {:?}", tok)),
                }

                let iter_expr = self.parse_expression()?;
                if self.peek() != &Token::Symbol(Symbol::LBrace) {
                    return Err(format!(
                        "Expected '{{' for for-loop body, got {:?}",
                        self.peek()
                    ));
                }
                let body = Box::new(self.parse_statement()?);
                Ok(Statement::For(var_name, typ, modifier, iter_expr, body))
            }
            Token::Keyword(Keyword::While) => {
                self.consume(); // consume 'while'
                let cond = self.parse_expression()?;
                if self.peek() != &Token::Symbol(Symbol::LBrace) {
                    return Err(format!(
                        "Expected '{{' for while-loop body, got {:?}",
                        self.peek()
                    ));
                }
                let body = Box::new(self.parse_statement()?);
                Ok(Statement::While(cond, body))
            }
            Token::Keyword(Keyword::Until) => {
                self.consume(); // consume 'until'
                let cond = self.parse_expression()?;
                if self.peek() != &Token::Symbol(Symbol::LBrace) {
                    return Err(format!(
                        "Expected '{{' for until-loop body, got {:?}",
                        self.peek()
                    ));
                }
                let body = Box::new(self.parse_statement()?);
                Ok(Statement::Until(cond, body))
            }
            Token::Keyword(Keyword::Do) => {
                self.consume(); // consume 'do'
                if self.peek() != &Token::Symbol(Symbol::LBrace) {
                    return Err(format!(
                        "Expected '{{' for do-loop body, got {:?}",
                        self.peek()
                    ));
                }
                let body = Box::new(self.parse_statement()?);
                match self.consume() {
                    Token::Keyword(Keyword::While) => {
                        let cond = self.parse_expression()?;
                        self.expect(&Token::Symbol(Symbol::Semicolon))?;
                        Ok(Statement::DoWhile(body, cond))
                    }
                    Token::Keyword(Keyword::Until) => {
                        let cond = self.parse_expression()?;
                        self.expect(&Token::Symbol(Symbol::Semicolon))?;
                        Ok(Statement::DoUntil(body, cond))
                    }
                    tok => Err(format!(
                        "Expected 'while' or 'until' after do-block, got {:?}",
                        tok
                    )),
                }
            }
            Token::Keyword(Keyword::Match) => {
                self.consume(); // consume 'match'
                let match_expr = self.parse_expression()?;
                if self.peek() == &Token::Keyword(Keyword::With) {
                    self.consume();
                }
                self.expect(&Token::Symbol(Symbol::LBrace))?;
                let mut cases = Vec::new();
                while self.peek() != &Token::Symbol(Symbol::RBrace) {
                    let pattern = match self.peek() {
                        Token::Symbol(Symbol::Star) => {
                            self.consume();
                            MatchPattern::Wildcard
                        }
                        Token::Ident(name) if name == "_" => {
                            self.consume();
                            MatchPattern::Wildcard
                        }
                        _ => MatchPattern::Test(self.parse_or_expression()?),
                    };

                    self.expect(&Token::Symbol(Symbol::Assign))?;
                    self.expect(&Token::Symbol(Symbol::Gt))?;
                    let body = self.parse_expression()?;
                    self.expect(&Token::Symbol(Symbol::Semicolon))?;
                    cases.push(MatchCase { pattern, body });
                }
                self.expect(&Token::Symbol(Symbol::RBrace))?;
                Ok(Statement::Match(MatchStmt {
                    expr: Some((match_expr, "__match".to_string())),
                    cases,
                }))
            }
            Token::Keyword(Keyword::Return) => {
                self.consume(); // consume 'return'
                let expr = if self.peek() != &Token::Symbol(Symbol::Semicolon) {
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                self.expect(&Token::Symbol(Symbol::Semicolon))?;
                Ok(Statement::Return(expr))
            }
            Token::Symbol(Symbol::LBrace) => {
                self.consume(); // consume '{'
                let mut stmts = Vec::new();

                while self.peek() != &Token::Symbol(Symbol::RBrace) {
                    stmts.push(self.parse_statement()?);
                }

                self.expect(&Token::Symbol(Symbol::RBrace))?;
                Ok(Statement::Block(stmts))
            }
            Token::Symbol(Symbol::Semicolon) => {
                self.consume();
                Ok(Statement::Empty)
            }
            _ => {
                let expr = self.parse_expression()?;
                self.expect(&Token::Symbol(Symbol::Semicolon))?;
                Ok(Statement::Expr(expr))
            }
        }
    }

    pub fn parse_program(&mut self) -> Result<(Vec<Function>, Vec<TypeDef>), String> {
        let mut functions = Vec::new();
        let mut type_defs = Vec::new();

        while self.peek() != &Token::EOF {
            match self.peek() {
                Token::Keyword(Keyword::Fun) => {
                    functions.push(self.parse_function()?);
                }
                Token::Keyword(Keyword::Def) => {
                    self.consume(); // consume 'def'
                    let name = if let Token::Ident(name) = self.consume() {
                        name
                    } else {
                        return Err("Expected type name".to_string());
                    };

                    self.expect(&Token::Keyword(Keyword::As))?;

                    match self.peek() {
                        Token::Keyword(Keyword::Struct) => {
                            self.consume(); // consume 'struct'
                            let fields = if self.peek() == &Token::Symbol(Symbol::LBrace) {
                                self.parse_struct_fields()?
                            } else {
                                Vec::new()
                            };
                            type_defs.push(TypeDef::Struct {
                                name: name.clone(),
                                fields,
                            });
                            if self.peek() == &Token::Symbol(Symbol::Semicolon) {
                                self.consume();
                            }
                            continue;
                        }
                        Token::Keyword(Keyword::MethodMap) => {
                            self.consume(); // consume 'methodmap'
                            let mut binds = Vec::new();
                            // Optional "binds <Type>" clause.
                            if let Token::Ident(kw) = self.peek()
                                && kw == "binds"
                            {
                                self.consume();
                                binds.push(self.parse_type()?);
                                while self.peek() == &Token::Symbol(Symbol::Comma) {
                                    self.consume(); // consume ','
                                    binds.push(self.parse_type()?);
                                }
                            }
                            let methods = if self.peek() == &Token::Symbol(Symbol::LBrace) {
                                self.parse_methodmap_methods()?
                            } else {
                                Vec::new()
                            };
                            type_defs.push(TypeDef::MethodMap {
                                name: name.clone(),
                                binds,
                                methods,
                            });
                            if self.peek() == &Token::Symbol(Symbol::Semicolon) {
                                self.consume();
                            }
                            continue;
                        }
                        _ => {
                            let typ = self.parse_type()?;
                            type_defs.push(TypeDef::Alias(name, typ));
                            if self.peek() == &Token::Symbol(Symbol::Semicolon) {
                                self.consume();
                            }
                            continue;
                        }
                    };
                }
                Token::Keyword(Keyword::Include) => {
                    self.consume(); // consume 'include'
                    match self.consume() {
                        Token::String(_) => {}
                        tok => {
                            return Err(format!("Expected include path string, got {:?}", tok));
                        }
                    }
                    self.expect(&Token::Symbol(Symbol::Semicolon))?;
                }
                _ => return Err(format!("Unexpected token at top level: {:?}", self.peek())),
            }
        }

        Ok((functions, type_defs))
    }
}
