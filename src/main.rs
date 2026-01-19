use std::fs;
use std::io::{self, Write};
use std::path::Path;

use sum_store::{Role, SumStore};

const SUM_FILE: &str = "sum.txt";

fn read_line(prompt: &str) -> String {
    let mut input = String::new();
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

fn read_i32(prompt: &str) -> i32 {
    loop {
        let input = read_line(prompt);
        match input.parse::<i32>() {
            Ok(num) => return num,
            Err(_) => println!("Please enter a valid integer."),
        }
    }
}

fn load_sum_from_file() -> i32 {
    if Path::new(SUM_FILE).exists() {
        fs::read_to_string(SUM_FILE)
            .ok()
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(0)
    } else {
        0
    }
}

fn save_sum_to_file(sum: i32) {
    if let Err(e) = fs::write(SUM_FILE, sum.to_string()) {
        println!("Warning: failed to persist sum: {}", e);
    }
}

fn main() {
    // Load persisted state first
    let initial_sum = load_sum_from_file();
    let mut store = SumStore::with_sum(initial_sum);

    let admin_input = read_line("Are you an admin? (Y/N): ");
    let is_admin = admin_input.eq_ignore_ascii_case("y");

    if is_admin {
        println!("Admin access granted.");
        let a = read_i32("Enter first number: ");
        let b = read_i32("Enter second number: ");

        match store.set_sum(Role::Admin, a, b) {
            Ok(sum) => {
                println!("Sum stored successfully: {}", sum);
                save_sum_to_file(sum);
            }
            Err(err) => println!("Error: {:?}", err),
        }
    } else {
        println!("Non-admin access. You may only view the sum.");
    }

    println!("Current stored sum: {}", store.get_sum());
}
