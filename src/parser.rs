use crate::lex::{Token, TokenType};

#[derive(Debug)]
pub enum Statement {
    Select {                            // GIMME
        fields: Vec<String>,             // "NAME", "AGE" or "*"
        table: String,                  // Table name, required but ignored
        condition: Option<Condition>,   // Conditions like "ID = 1"
        asap: bool,
    },
    Insert {                            // SHOVE
        table: String,                  // Table name, required but ignored
        key: String,                    // DATA(?1, ?2) -> First value (?1)
        value: String,                  // DATA(?1, ?2) -> Second value (?2)
        asap: bool,
    },
    Delete {                            // YEET
        table: String,                  // Table name, required but ignored
        condition: Option<Condition>,   // Conditions like "AGE > 40"
        asap: bool,
    },
}

#[derive(Debug)]
pub struct Condition {
    pub field: String,
    pub op: String,
    pub value: String,
}


pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    // Constructor
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    // Get current pos value (token)
    pub fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    // Get current pos value (token) and increment pos to pos+1
    pub fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        self.pos += 1;
        tok
    }

    // HELPER FN: Check type of token
    pub fn expect(&mut self, kind: TokenType) -> Result<Token, String> {
        match self.next() {
            Some(t) if t.token_type == kind => Ok(t.clone()),
            Some(t) => Err(format!("expected {:?}, got {:?}", kind, t.token_type)),
            None => Err(format!("expected {:?}, but hit EOF", kind)),
        }
    }

    // PARSE FN: Select Query
    pub fn parse_select(&mut self) -> Result<Statement, String> {
        // GIMME [fields] FROM table [WHERE cond] [ASAP]

        let mut fields = vec![];

        // Loop until FROM, adding all fields in the vector
        loop {
            match self.peek().cloned() {
                Some(Token { token_type: TokenType::From, .. }) => {
                    self.next();
                    break;
                },
                Some(tok) => {
                    self.next();
                    if let TokenType::Ident | TokenType::Star = tok.token_type {
                        fields.push(tok.lexeme.clone());
                    }
                },
                None => return Err("unexpected EOF in GIMME fields".into()),
            }
        }

        // Table name
        let table = match self.next() {
            Some(tok) if tok.token_type == TokenType::Ident => tok.lexeme.clone(),
            Some(tok) => return Err(format!("expected table name, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF after FROM".into()),
        };

        // Optional WHERE clause
        let mut condition = None;
        if let Some(Token { token_type: TokenType::Where, .. }) = self.peek() {
            self.next();  // Consume WHERE
            let field = self.expect(TokenType::Ident)?.lexeme;
            let op = self.next().ok_or("expected operator")?.lexeme.clone();
            let value = self.next().ok_or("expected value")?.lexeme.clone();
            condition = Some(Condition { field, op, value });
        }

        // Optional ASAP
        let mut asap = false;
        if let Some(Token { token_type: TokenType::Asap, .. }) = self.peek() {
            self.next();
            asap = true;
        }

        Ok(Statement::Select{ fields, table, condition, asap })
    }

    // PARSE FN: Insert Query
    pub fn parse_insert(&mut self) -> Result<Statement, String> {
        // SHOVE INTO table DATA (val1, val2[, ...vals]) [ASAP]

        // Check for INTO keyword
        match self.next() {
            Some(tok) if tok.token_type == TokenType::Into => {},
            Some(tok) => return Err(format!("expected INTO, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF in SHOVE (INSERT) statement".into()),
        }

        // Table name
        let table = match self.next() {
            Some(tok) if tok.token_type == TokenType::Ident => tok.lexeme.clone(),
            Some(tok) => return Err(format!("expected table name, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF after INTO".into()),
        };

        // Check for DATA keyword
        match self.next() {
            Some(tok) if tok.token_type == TokenType::Data => {},
            Some(tok) => return Err(format!("expected DATA, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF after table name".into()),
        }

        // Extract key-value pair data from (<...>)
        let mut key: String = String::new();
        let mut value: String = String::new();
        match self.next() {
            Some(tok) if tok.token_type == TokenType::LParen => {
                loop {
                    match self.peek().cloned() {
                        Some(Token { token_type: TokenType::RParen, .. }) => {
                            self.next();
                            break;
                        },
                        Some(_) => {
                            // KEY
                            let key_tok = self.next().ok_or("unexpected EOF, expected key")?;
                            if key_tok.token_type != TokenType::Str {
                                return Err(format!("expected string key, got {:?}", key_tok.token_type));
                            }
                            key = key_tok.lexeme.clone();

                            // Handle Comma
                            if let Some(Token { token_type: TokenType::Comma, .. }) = self.peek() {
                                self.next();
                            }

                            // VALUE
                            let val_tok = self.next().ok_or("unexpected EOF, expected value")?;
                            if val_tok.token_type != TokenType::Str {
                                return Err(format!("expected string value, got {:?}", val_tok.token_type));
                            }
                            value = val_tok.lexeme.clone();

                            // Handle Comma
                            if let Some(Token { token_type: TokenType::Comma, .. }) = self.peek() {
                                self.next();
                            }
                        },
                        None => return Err("unexpected EOF after DATA".into())
                    }
                }
            },
            Some(tok) => return Err(format!("expected '(', got {:?}", tok.token_type)),
            None => return Err("unexpected EOF after DATA".into()),
        }

        // Check ASAP
        let mut asap = false;
        if let Some(Token { token_type: TokenType::Asap, .. }) = self.peek() {
            self.next();
            asap = true;
        }

        Ok(Statement::Insert{ table, key, value, asap })
    }

    // PARSE FN: Delete Query
    pub fn parse_delete(&mut self) -> Result<Statement, String> {
        // YEET FROM table [WHERE condition] [ASAP]

        // Check for FROM keyword
        match self.next() {
            Some(tok) if tok.token_type == TokenType::From => {},
            Some(tok) => return Err(format!("expected From, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF in YEET (DELETE) statement".into()),
        }

        // Table name
        let table = match self.next() {
            Some(tok) if tok.token_type == TokenType::Ident => tok.lexeme.clone(),
            Some(tok) => return Err(format!("expected table name, got {:?}", tok.token_type)),
            None => return Err("unexpected EOF after FROM".into()),
        };

        // Optional WHERE clause
        let mut condition = None;
        if let Some(Token { token_type: TokenType::Where, .. }) = self.peek() {
            self.next();  // Consume WHERE
            let field = self.expect(TokenType::Ident)?.lexeme;
            let op = self.next().ok_or("expected operator")?.lexeme.clone();
            let value = self.next().ok_or("expected value")?.lexeme.clone();
            condition = Some(Condition { field, op, value });
        }

        // Optional ASAP
        let mut asap = false;
        if let Some(Token { token_type: TokenType::Asap, .. }) = self.peek() {
            self.next();
            asap = true;
        }

        Ok(Statement::Delete{ table, condition, asap })
    }

    // Core parser function
    pub fn parse(&mut self) -> Result<Statement, String> {
        // First token must be YO or PLEASE
        let first = self.next().ok_or("Empty input")?;
        match first.token_type {
            TokenType::Yo | TokenType::Please => {},
            _ => return Err("way too rude, I don't wanna work".into()),
        }

        // Now check the actual query type
        match self.next().map(|t| &t.token_type) {
            Some(TokenType::Gimme) => self.parse_select(),
            Some(TokenType::Shove) => self.parse_insert(),
            Some(TokenType::Yeet) => self.parse_delete(),
            other => Err(format!("unexpected command: {:?}", other))
        }
    }
}
