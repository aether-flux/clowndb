use lex::lexer;

mod lex;

fn main() {
    // let tokens = lexer("YO GIMME * FROM USERS WHERE KEY = \"foo\"");
    let tokens = lexer("YO SHOVE INTO USERS DATA (1, 24, \"Hello\")");
    println!("Tokens: {:#?}", tokens);
}
