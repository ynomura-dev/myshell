use std::io::{self, Write};
use std::process::Command;
use std::env;

fn main() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input == "exit" {
            break;
        }

        let mut parts = input.split_whitespace();
        let command = parts.next();
        let args: Vec<&str> = parts.collect();

        if let Some(cmd) = command {
            if cmd == "cd" {
                if args.is_empty() {
                    println!("{}", env::current_dir().unwrap().display());
                } else {
                    let path = args.get(0).unwrap_or(&"/");
                    env::set_current_dir(path).unwrap();
                }
            } else {
                match Command::new(cmd).args(&args).spawn() {
                    Ok(mut child) => { child.wait().unwrap(); }
                    Err(_) => println!("command not found: {}", cmd),
                }
            }
        }
    }
}