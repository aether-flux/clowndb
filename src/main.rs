use lex::lexer;
use parser::Parser;

mod lex;
mod parser;

fn main() {
    // let tokens = lexer("YO GIMME * FROM USERS WHERE KEY = \"foo\"");
    // let tokens = lexer("YO GIMME * FROM STUDENTS");
    // let tokens = lexer("YO SHOVE INTO USERS DATA (\"FOO\", \"BAR\", \"HELLOOOO\", \"WWOORRRLLDD\") ASAP");
    let tokens = lexer("YO YEET from STUDENTS");

    let mut parser = Parser::new(tokens);
    let stmt = parser.parse();
    println!("{:#?}", stmt);
}
