use rand::Rng;
use std::env;
use std::io;
use std::process;

fn build_charset(use_upper: bool, use_digits: bool, use_symbols: bool) -> Vec<char> {
    let mut charset = Vec::new();
    add_chars(&mut charset, "abcdefghijklmnopqrstuvwxyz");
    if use_upper {
        add_chars(&mut charset, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    }
    if use_digits {
        add_chars(&mut charset, "0123456789")
    };
    if use_symbols {
        add_chars(&mut charset, "!@#$%^&*-_=+?")
    };
    charset
}

fn add_chars(charset: &mut Vec<char>, chars: &str) {
    for c in chars.chars() {
        charset.push(c);
    }
}

fn generate(charset: &[char], length: usize) -> String {
    let mut rng = rand::thread_rng();
    let mut password = String::new();

    for _ in 0..length {
        let index = rng.gen_range(0..charset.len());
        password.push(charset[index]);
    }

    password
}

fn count_kinds(password: &str) -> (usize, usize, usize, usize) {
    let mut lower = 0;
    let mut upper = 0;
    let mut digits = 0;
    let mut symbols = 0;
    for c in password.chars() {
        if c.is_ascii_lowercase() {
            lower += 1
        }
        if c.is_ascii_uppercase() {
            upper += 1
        }
        if c.is_ascii_digit() {
            digits += 1
        } else {
            symbols += 1
        }
    }

    (lower, upper, digits, symbols)
}

fn add_to_history(history: &mut Vec<String>, password: String) {
    history.push(password);
}

fn print_history(history: &[String]) {
    println!("--- History ({} passwords) ---", history.len());

    for i in 0..history.len() {
        println!("{}. {}", i + 1, history[i])
    }
}

#[derive(Debug)]
enum Strength {
    Weak,
    Medium,
    Strong,
}

impl Strength {
    fn label(&self) -> &'static str {
        match self {
            Strength::Weak => "weak",
            Strength::Medium => "medium",
            Strength::Strong => "strong",
        }
    }
}

fn strength(password: &str) -> Strength {
    let (lower, upper, digits, symbols) = count_kinds(password); // you wrote this already!
    let mut score = 0;
    let length = password.chars().count();

    if length >= 8 {
        score += 1;
    }
    if length >= 12 {
        score += 1;
    }
    if length >= 16 {
        score += 1;
    }
    if lower > 0 {
        score += 1;
    };
    if upper > 0 {
        score += 1;
    };

    if digits > 0 {
        score += 1;
    };

    if symbols > 0 {
        score += 1;
    };

    if score <= 3 {
        Strength::Weak
    } else if score <= 5 {
        Strength::Medium
    } else {
        Strength::Strong
    }
}

fn ask(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

struct PasswordOptions {
    length: usize,
    use_upper: bool,
    use_digits: bool,
    use_symbols: bool,
}

impl PasswordOptions {
    fn charset(&self) -> Vec<char> {
        build_charset(self.use_upper, self.use_digits, self.use_symbols)
    }

    fn new(length: usize) -> PasswordOptions {
        PasswordOptions {
            length,
            use_upper: true,
            use_digits: true,
            use_symbols: true,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{} characters , upper:{} , digits:{} , symbols:{} ",
            self.length, self.use_upper, self.use_digits, self.use_symbols
        )
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let length = match args.get(1) {
        Some(text) => match text.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                eprintln!(
                    "Error: '{}' is not a number. Example: cargo run -- 20",
                    text
                );
                process::exit(1);
            }
        },
        None => 16,
    };

    if length < 4 {
        eprintln!("Error: the length must be at least 4");
        process::exit(1);
    }

    let options = PasswordOptions::new(length);
    println!("Options: {}", options.describe());

    let charset = options.charset();
    println!("Charset has {} characters", charset.len());
    let mut history = Vec::new();
    for _ in 0..3 {
        let password = generate(&charset, options.length);
        let (lower, upper, digits, symbols) = count_kinds(&password);
        println!(
            "{}  (lower: {}, upper: {}, digits: {}, symbols: {})",
            password, lower, upper, digits, symbols
        );
        println!("{} ({:?})", password, strength(&password).label());
        add_to_history(&mut history, password);
    }

    print_history(&history);

    let simple = build_charset(false, true, false);
    println!("Only lowercase + digits: {}", generate(&simple, 12));

    println!("--- Strength check ---");
    let tests = ["abc", "password123", "Summer2024", "Qx7!m9@Zk2#Lp4$w"];
    for i in 0..tests.len() {
        println!("{:<20} → {}", tests[i], strength(tests[i]).label());
    }
    let mine = ask("Type a password to check:");
    println!("'{}' is {}", mine, strength(&mine).label());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_strength_is_weak() {
        assert_eq!(strength("abc").label(), "weak");
    }
    #[test]
    fn check_strength_is_medium() {
        assert_eq!(strength("Summer2024").label(), "medium");
    }
    #[test]
    fn check_strength_is_strong() {
        assert_eq!(strength("Qx7!m9@Zk2#Lp4$w").label(), "strong");
    }
}
