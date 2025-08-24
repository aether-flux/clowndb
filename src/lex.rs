#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // KEYWORDS
    Yo,     // YO
    Please, // PLEASE
    Gimme,  // GIMME
    Shove,  // SHOVE
    Yeet,   // YEET
    From,   // FROM
    Into,   // INTO
    Data,   // DATA
    Where,  // WHERE
    Asap,   // ASAP

    // SYMBOLS
    Star,   // *
    Comma,  // ,
    LParen, // (
    RParen, // )
    Eq,     // =
    Gt,     // >
    Lt,     // <
    Semi,   // ;

    // LITERALS
    Ident,  // users, products, keys, fields, etc.
    Num,    // numbers (23, 42, etc.)
    Str,    // strings ("hello", "sql", etc.)

    // MISC
    Eof,    // end of file/input
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub col: usize,
}

fn consume_while<F>(chars: &mut std::iter::Peekable<std::iter::Enumerate<std::str::Chars>>, cond: F) -> String
where
    F: Fn(char) -> bool,
{
    let mut buf = String::new();
    while let Some(&(col, c)) = chars.peek() {
        if cond(c) {
            buf.push(c);
            chars.next();
        } else {
            break;
        }
    }

    buf
}

pub fn lexer (input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = vec![];
    let mut chars = input.chars().enumerate().peekable();

    while let Some(&(col, ch)) = chars.peek() {
        match ch {
            'a'..='z' | 'A'..='Z' | '_' => {
                let ident = consume_while(&mut chars, |c| c.is_alphanumeric() || c == '_');
                let token_type = match ident.to_ascii_lowercase().as_str() {
                    "yo" => TokenType::Yo,
                    "please" | "pls" => TokenType::Please,
                    "gimme" => TokenType::Gimme,
                    "shove" => TokenType::Shove,
                    "yeet" => TokenType::Yeet,
                    "from" => TokenType::From,
                    "into" => TokenType::Into,
                    "data" => TokenType::Data,
                    "where" => TokenType::Where,
                    "asap" => TokenType::Asap,
                    _ => TokenType::Ident,
                };
                tokens.push(Token { token_type, lexeme: ident, col });
            }
            '0'..='9' => {
                let num = consume_while(&mut chars, |c| c.is_ascii_digit());
                tokens.push(Token { token_type: TokenType::Num, lexeme: num, col });
            }
            '"' => {
                chars.next();
                let str = consume_while(&mut chars, |c| c != '"');
                chars.next();
                tokens.push(Token { token_type: TokenType::Str, lexeme: str, col });
            }
            '*' => {
                tokens.push(Token { token_type: TokenType::Star, lexeme: "*".to_string(), col });
                chars.next();
            }
            '=' => {
                tokens.push(Token { token_type: TokenType::Eq, lexeme: "=".to_string(), col });
                chars.next();
            }
            '>' => {
                tokens.push(Token { token_type: TokenType::Gt, lexeme: ">".to_string(), col });
                chars.next();
            }
            '<' => {
                tokens.push(Token { token_type: TokenType::Lt, lexeme: "<".to_string(), col });
                chars.next();
            }
            ',' => {
                tokens.push(Token { token_type: TokenType::Comma, lexeme: ",".to_string(), col });
                chars.next();
            }
            '(' => {
                tokens.push(Token { token_type: TokenType::LParen, lexeme: "(".to_string(), col });
                chars.next();
            }
            ')' => {
                tokens.push(Token { token_type: TokenType::RParen, lexeme: ")".to_string(), col });
                chars.next();
            }
            ';' => {
                tokens.push(Token { token_type: TokenType::Semi, lexeme: ";".to_string(), col });
                chars.next();
            }
            _ => {
                chars.next();
            }
        }
    }

    tokens
}
