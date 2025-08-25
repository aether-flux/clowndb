use std::{env, io::{self, Write}, thread::sleep, time::Duration};
use rand::Rng;

use lex::{lexer, TokenType};
use parser::{Parser, Statement};
use store::Store;
use worth::determine_worth;

mod lex;
mod parser;
mod store;
mod worth;

// CURSE HELPER: Generate random number for query process duration
fn random_duration() -> f64 {
    let mut rng = rand::thread_rng();
    rng.gen_range(0.0001..60.0)
}

// CURSE HELPER: Generate random number for number of rows affected
fn random_rows() -> f64 {
    let mut rng = rand::thread_rng();
    rng.gen_range(0.5..10000.0)
}

// CURSE HELPER: Generate random duration for sleeping when ASAP isn't used
fn random_sleep() -> usize {
    let mut rng = rand::thread_rng();
    rng.gen_range(10..15) as usize
}

fn main() -> Result<(), String> {
    // Determine user's worth
    let worth = determine_worth();

    let mut store = Store::new();
    let clown_ascii = r"
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣤⣀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⡾⠋⠁⠀⠉⠻⣦⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡾⠁⠀⠀⠀⠀⠀⠘⣧⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣸⠇⠀⠀⠀⠀⠀⠀⠀⢹⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣿⣀⣤⣤⣤⣤⣤⣤⣄⣸⣇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣰⠞⠋⠉⠀⠀⢀⣀⣀⠀⠀⠈⠉⠙⠳⣆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⣠⡴⢶⣤⣀⣤⣄⠀⠀⠀⠀⠀⠀⣿⣠⡴⠾⠛⠛⠉⠉⠉⠉⠛⠓⠶⣦⣄⣽⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⢸⡏⠀⠀⠈⠉⠀⠙⠛⠛⠳⣆⣠⠾⠋⠁⣀⢤⠀⠀⠀⠀⠀⠀⠀⠀⡤⣀⠉⠛⢶⣄⠀⠀⣼⠛⠻⣶⠞⠛⢶⡄⠀⠀
⠀⣠⣼⣷⠀⠀⠀⠀⠀⠀⠀⠀⢀⡿⠁⠀⢠⠞⠁⠘⡇⠀⠀⠀⠀⠀⠀⢸⠁⠈⢳⡀⠀⠙⣷⡶⠟⠀⠀⠈⠀⠀⢠⡟⠀⠀
⣸⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠰⣿⠁⠀⠀⠘⠂⣄⣚⠁⠀⠀⠀⠀⠀⠀⠈⢓⣤⠔⠛⠀⢰⣏⠀⠀⠀⠀⠀⠀⠀⠙⠛⠻⣦
⠹⣦⣀⠀⠀⠀⠀⠀⠀⠀⣤⣤⠟⠀⠀⠀⣰⣿⣿⠉⣱⡄⠀⠀⠀⠀⢠⢾⣿⡏⠙⣆⠀⠀⢹⡟⠀⠀⠀⠀⠀⠀⠀⠀⠀⣽
⠀⣼⠏⠀⠀⠀⠀⠀⠀⠀⠉⣷⠀⢀⠤⢄⣻⡙⠿⠟⣩⠇⢀⣀⣀⠀⠸⣜⠻⠿⢋⣟⡠⠄⡘⢷⣤⡄⠀⠀⠀⠀⠀⣀⣴⠟
⠀⠹⢦⣴⠀⠀⠀⠀⠀⠠⣶⡟⢰⠁⠀⠀⢹⠉⠓⠛⣡⠞⠛⠉⠉⠛⢷⣌⠙⠚⠉⡏⠀⠀⠈⣿⡁⠀⠀⠀⠀⠀⠀⢻⡅⠀
⠀⠀⠀⢿⡀⠀⠀⠀⠀⠀⣸⠇⠈⠢⣀⣠⠜⠀⠀⣸⠏⠀⠀⠀⠀⠀⠀⢻⡆⠀⠀⠳⡄⠀⠜⠙⢳⡆⠀⠀⣀⣀⣀⣼⠃⠀
⠀⠀⠀⠈⠙⠛⠷⣤⡴⢾⣏⠀⠀⠀⡞⠉⠉⠓⠦⣿⡀⠀⠀⠀⠀⠀⠀⢸⣷⠖⠉⠉⠙⡆⠀⠀⠀⣿⣤⡾⠋⠉⠁⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⣿⡀⠀⠀⣇⠀⠰⡀⠀⠈⢷⣄⠀⠀⠀⢀⣠⡟⠁⠀⡰⠃⠀⡎⠀⠀⢠⡟⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⢷⡀⠀⠸⡄⠀⠙⢦⡀⠀⠉⠛⠳⠚⠛⠁⠀⢀⠜⠁⠀⡼⠁⠀⢠⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢳⣄⠀⠘⢦⡀⠀⠙⠲⢤⣀⣀⣀⣀⡤⠖⠁⠀⣠⠞⠁⠀⣴⠟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⢷⣄⡀⠙⠲⢄⣀⠀⠀⠀⠀⠀⠀⣀⡤⠚⠁⢀⣤⠞⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠛⠶⣤⣀⣈⠉⠉⠉⠉⠉⠉⣀⣀⣤⠾⠛⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠉⠙⠛⠛⠛⠛⠋⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ";

    println!("{}", clown_ascii);
    println!("===================================================");
    println!("          CLOWN DB 42.06.9 (cursed-amd64)             ");
    println!("===================================================");
    println!("Welcome to CLOWN DB!");
    println!("Warning: DO NOT USE THIS DATABASE. IT'S A CURSE.");
    println!();
    println!("Type 'help;' or '\\h' for help. Type '\\c' to clear the screen. (None of these work btw.)");
    println!("Connected to a instance on localhost (127.0.0.1:6666) (Spoiler: It's not.)");
    println!("Server version: ClownDB v42.06.9-evil (HaHaHa build)");
    println!();
    println!("Session ID: 0x{:X}", rand::random::<u32>());
    println!("===================================================");
    println!("\n\n");

    loop {
        if !worth {
            println!("YOUR BLOODLINE IS NOT WORTHY OF FIGHTING AGAINST THIS CURSE!");
            println!("NEVER AGAIN SET FOOT IN HERE!!!");
            break;
        }

        print!("\nclowndb > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("couldn't read input, try again");
            continue;
        }

        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            println!("okay you are free from this nightmare (for now)");
            break;
        }

        if input.eq_ignore_ascii_case("hi") {
            println!("bro sybau and just give me your query");
            continue;
        }

        // Generate random numbers
        let duration = random_duration();
        let rows = random_rows();

        // Just decide to not work if not in the mood
        if rows < 2000.0 {
            println!("nah this query feels too fishy");
            continue;
        } else if rows > 3000.0 && rows < 9000.0 {
            println!("WARNING: hah gotcha ;)\n");
        } else if rows > 9000.0 {
            println!("You said: {}", input);
            continue;
        } else {
            println!("ERROR: Segmentation fault (core dumped)");
            println!("Not like I care though lol\n");
        }

        // MAIN PARSING FLOW START
        // Lexer -> Tokens
        let tokens = lexer(input);

        // Parser -> (noob-level) AST
        let mut parser = Parser::new(tokens);
        let stmt = parser.parse()?;

        // Match statement for different cases/queries
        match stmt {
            Statement::Select { fields, table, condition, asap } => {
                // Take extra time is it doesn't need to be ASAP
                if !asap {
                    sleep(Duration::from_secs(random_sleep() as u64));
                }

                let data = store.get_data(condition);

                println!("------------------------------------------------------------------------------------");
                println!("{:<35}|{:>35}", "Key", "Value");
                println!("------------------------------------------------------------------------------------");
                for (k, v) in &data {
                    println!("{:<35}|{:>35}", k, v);
                }

                println!("\n...ok! {} rows affected! <took {} seconds>", rows as usize, duration);
            }
            Statement::Insert { table, key, value, asap } => {
                // Take extra time is it doesn't need to be ASAP
                if !asap {
                    sleep(Duration::from_secs(random_sleep() as u64));
                }

                store.insert_data(key, value);
                println!("ok... {} rows affected! <took {} seconds>", rows, duration);
            }
            Statement::Delete { table, condition, asap } => {
                // Take extra time is it doesn't need to be ASAP
                if !asap {
                    sleep(Duration::from_secs(random_sleep() as u64));
                }

                store.delete_data(condition);
                println!("ok... {} rows affected! <took {} seconds>", rows, duration);
            }
            _ => {
                println!("i have no idea what you're trying to say");
            }
        }
    }

    Ok(())
}
