use std::io::{self, Write};

use sum_store::{Role, SumStore};

fn read_line(prompt: &str) -> String {
    let mut input = String::new();
    print!("{}", prompt);
    // Flush is important so the prompt prints before reading input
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
            Err(_) => {
                println!("Please enter a valid integer.");
            }
        }
    }
}

fn main() {
    let mut store = SumStore::new();

    let admin_input = read_line("Are you an admin? (Y/N): ");
    let is_admin = admin_input.eq_ignore_ascii_case("y");

    if is_admin {
        println!("Admin access granted.");

        let a = read_i32("Enter first number: ");
        let b = read_i32("Enter second number: ");

        match store.set_sum(Role::Admin, a, b) {
            Ok(sum) => println!("Sum stored successfully: {}", sum),
            Err(err) => println!("Error setting sum: {:?}", err),
        }
    } else {
        println!("Non-admin access.");
        println!("You are not allowed to update the sum.");
    }

    // Getter is always accessible
    println!("Current stored sum: {}", store.get_sum());
}
