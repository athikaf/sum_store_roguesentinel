use std::io::{self, Write};

use sum_store::{persistence, Role, SumStore};

const SUM_FILE: &str = "sum.txt";

// Demo-only secret.
// Real world: read from env var / keychain / vault / KMS.
const DEMO_SECRET: &str = "dev-only-secret-change-me";

fn read_line(prompt: &str) -> String {
    let mut input = String::new();
    print!("{prompt}");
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

fn main() {
    // Load persisted sum under a shared file lock (readers don't block readers) and verify MAC.
    let initial_sum = match persistence::load_sum_locked(SUM_FILE, DEMO_SECRET) {
        Ok(sum) => sum,
        Err(persistence::PersistenceError::InvalidMac) => {
            println!("Warning: persistence file failed integrity check (tampering detected).");
            println!("Resetting stored sum to 0.");
            0
        }
        Err(e) => {
            println!("Warning: failed to load sum ({e:?}). Starting from 0.");
            0
        }
    };

    let mut store = SumStore::with_sum(initial_sum);

    let admin_input = read_line("Are you an admin? (Y/N): ");
    let is_admin = admin_input.eq_ignore_ascii_case("y");

    if is_admin {
        println!("Admin access granted.");

        let a = read_i32("Enter first number: ");
        let b = read_i32("Enter second number: ");

        match store.set_sum(Role::Admin, a, b) {
            Ok(sum) => {
                println!("Sum stored successfully: {sum}");

                // Persist under an exclusive lock (writers are exclusive).
                if let Err(e) = persistence::save_sum_locked(SUM_FILE, DEMO_SECRET, sum) {
                    println!("Warning: failed to persist sum: {e:?}");
                }
            }
            Err(err) => println!("Error setting sum: {err:?}"),
        }
    } else {
        println!("Non-admin access. You may only view the sum.");
    }

    println!("Current stored sum: {}", store.get_sum());
}
