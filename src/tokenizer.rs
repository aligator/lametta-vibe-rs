use crate::token::{Keyword, Symbol, Token};

pub struct Tokenizer {
    input: String,
    position: usize,
}

impl Tokenizer {
    pub fn new(input: String) -> Self {
        Self { input, position: 0 }
    }

    fn peek_char(&self) -> Option<char> {
        self.input[self.position..].chars().next()
    }

    fn consume_char(&mut self) -> Option<char> {
        let c = self.peek_char();
        if let Some(c) = c {
            self.position += c.len_utf8();
        }
        c
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek_char() {
            if c.is_whitespace() {
                self.consume_char();
            } else if c == '/' {
                if let Some(next) = self.input[self.position + 1..].chars().next() {
                    if next == '/' {
                        // Line comment
                        while let Some(c) = self.consume_char() {
                            if c == '\n' {
                                break;
                            }
                        }
                    } else if next == '*' {
                        // Block comment
                        self.consume_char(); // consume '/'
                        self.consume_char(); // consume '*'
                        while let (Some(c1), Some(c2)) = (self.consume_char(), self.peek_char()) {
                            if c1 == '*' && c2 == '/' {
                                self.consume_char(); // consume '/'
                                break;
                            }
                        }
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while let Some(c) = self.peek_char() {
            if c.is_alphanumeric() || c == '_' {
                self.consume_char();
            } else {
                break;
            }
        }
        self.input[start..self.position].to_string()
    }

    fn read_number(&mut self) -> String {
        let start = self.position;
        let mut has_dot = false;

        while let Some(c) = self.peek_char() {
            if c.is_ascii_digit() {
                self.consume_char();
            } else if c == '.' && !has_dot {
                has_dot = true;
                self.consume_char();
            } else {
                break;
            }
        }

        self.input[start..self.position].to_string()
    }

    fn read_string(&mut self) -> Result<String, String> {
        self.consume_char(); // consume opening quote
        let mut out = String::new();
        let mut escape = false;

        while let Some(c) = self.consume_char() {
            if escape {
                let decoded = match c {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '\\' => '\\',
                    '"' => '"',
                    '\'' => '\'',
                    '0' => '\0',
                    other => other,
                };
                out.push(decoded);
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                return Ok(out);
            } else {
                out.push(c);
            }
        }

        if escape {
            return Err("Unterminated escape sequence in string literal".to_string());
        }

        Err("Unterminated string literal".to_string())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while self.position < self.input.len() {
            self.skip_whitespace();

            if let Some(c) = self.peek_char() {
                match c {
                    'a'..='z' | 'A'..='Z' | '_' => {
                        let ident = self.read_identifier();
                        let token = match ident.as_str() {
                            "fun" => Token::Keyword(Keyword::Fun),
                            "def" => Token::Keyword(Keyword::Def),
                            "as" => Token::Keyword(Keyword::As),
                            "enum" => Token::Keyword(Keyword::Enum),
                            "struct" => Token::Keyword(Keyword::Struct),
                            "methodmap" => Token::Keyword(Keyword::MethodMap),
                            "if" => Token::Keyword(Keyword::If),
                            "else" => Token::Keyword(Keyword::Else),
                            "for" => Token::Keyword(Keyword::For),
                            "while" => Token::Keyword(Keyword::While),
                            "until" => Token::Keyword(Keyword::Until),
                            "do" => Token::Keyword(Keyword::Do),
                            "match" => Token::Keyword(Keyword::Match),
                            "with" => Token::Keyword(Keyword::With),
                            "return" => Token::Keyword(Keyword::Return),
                            "break" => Token::Keyword(Keyword::Break),
                            "continue" => Token::Keyword(Keyword::Continue),
                            "let" => Token::Keyword(Keyword::Let),
                            "auto" => Token::Keyword(Keyword::Auto),
                            "any" => Token::Keyword(Keyword::Any),
                            "open" => Token::Keyword(Keyword::Open),
                            "none" => Token::Keyword(Keyword::None),
                            "export" => Token::Keyword(Keyword::Export),
                            "public" => Token::Keyword(Keyword::Public),
                            "protected" => Token::Keyword(Keyword::Protected),
                            "private" => Token::Keyword(Keyword::Private),
                            "native" => Token::Keyword(Keyword::Native),
                            "copy" => Token::Keyword(Keyword::Copy),
                            "ref" => Token::Keyword(Keyword::Ref),
                            "const" => Token::Keyword(Keyword::Const),
                            "move" => Token::Keyword(Keyword::Move),
                            "is" => Token::Keyword(Keyword::Is),
                            "or" => Token::Keyword(Keyword::Or),
                            "new" => Token::Keyword(Keyword::New),
                            "type_of" => Token::Keyword(Keyword::TypeOf),
                            "true" => Token::Keyword(Keyword::True),
                            "false" => Token::Keyword(Keyword::False),
                            "include" => Token::Keyword(Keyword::Include),
                            _ => Token::Ident(ident),
                        };
                        tokens.push(token);
                    }
                    '0'..='9' => {
                        let num = self.read_number();
                        tokens.push(Token::Number(num));
                    }
                    '"' => {
                        let s = self.read_string()?;
                        tokens.push(Token::String(s));
                    }
                    '\'' => {
                        self.consume_char(); // consume opening quote
                        let c = self.consume_char().ok_or("Expected character")?;
                        if self.consume_char() != Some('\'') {
                            return Err("Expected closing quote".to_string());
                        }
                        tokens.push(Token::Char(c));
                    }
                    '(' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::LParen));
                    }
                    ')' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::RParen));
                    }
                    '{' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::LBrace));
                    }
                    '}' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::RBrace));
                    }
                    '[' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::LBracket));
                    }
                    ']' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::RBracket));
                    }
                    ',' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Comma));
                    }
                    ':' => {
                        self.consume_char();
                        if self.peek_char() == Some(':') {
                            self.consume_char();
                            if self.peek_char() == Some('?') {
                                self.consume_char();
                                tokens.push(Token::Symbol(Symbol::StreamFilter));
                            } else if self.peek_char() == Some('%') {
                                self.consume_char();
                                tokens.push(Token::Symbol(Symbol::StreamReduce));
                            } else if self.peek_char() == Some('_') {
                                self.consume_char();
                                tokens.push(Token::Symbol(Symbol::StreamFlatten));
                            } else if self.peek_char() == Some('[') {
                                self.consume_char();
                                tokens.push(Token::Symbol(Symbol::StreamGroup));
                            } else {
                                tokens.push(Token::Symbol(Symbol::StreamForEach));
                            }
                        } else {
                            tokens.push(Token::Symbol(Symbol::Colon));
                        }
                    }
                    ';' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Semicolon));
                    }
                    '.' if self.position + 2 < self.input.len()
                        && &self.input[self.position..self.position + 3] == "..." =>
                    {
                        self.position += 3;
                        tokens.push(Token::Symbol(Symbol::Ellipsis));
                    }
                    '.' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Dot));
                    }
                    '#' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Hash));
                    }
                    '+' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Plus));
                    }
                    '-' => {
                        self.consume_char();
                        if self.peek_char() == Some('>') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Arrow));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Minus));
                        }
                    }
                    '*' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Star));
                    }
                    '/' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Slash));
                    }
                    '%' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Percent));
                    }
                    '&' => {
                        self.consume_char();
                        if self.peek_char() == Some('&') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::And));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Amp));
                        }
                    }
                    '|' => {
                        self.consume_char();
                        if self.peek_char() == Some('|') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Or));
                        } else if self.peek_char() == Some('>') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::PipeOp));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Pipe));
                        }
                    }
                    '^' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Caret));
                    }
                    '~' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Tilde));
                    }
                    '<' => {
                        self.consume_char();
                        if self.peek_char() == Some('<') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Shl));
                        } else if self.peek_char() == Some('=') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Le));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Lt));
                        }
                    }
                    '>' => {
                        self.consume_char();
                        if self.peek_char() == Some('>') {
                            self.consume_char();
                            if self.peek_char() == Some('>') {
                                self.consume_char();
                                tokens.push(Token::Symbol(Symbol::UShr));
                            } else {
                                tokens.push(Token::Symbol(Symbol::Shr));
                            }
                        } else if self.peek_char() == Some('=') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Ge));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Gt));
                        }
                    }
                    '=' => {
                        self.consume_char();
                        if self.peek_char() == Some('=') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Eq));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Assign));
                        }
                    }
                    '!' => {
                        self.consume_char();
                        if self.peek_char() == Some('=') {
                            self.consume_char();
                            tokens.push(Token::Symbol(Symbol::Ne));
                        } else {
                            tokens.push(Token::Symbol(Symbol::Not));
                        }
                    }
                    '?' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::Question));
                    }
                    '@' => {
                        self.consume_char();
                        tokens.push(Token::Symbol(Symbol::At));
                    }
                    _ => return Err(format!("Unexpected character: {}", c)),
                }
            }
        }

        tokens.push(Token::EOF);
        Ok(tokens)
    }
}
