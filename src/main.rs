use sum_store::{Role, SumStore};

fn main() {
    let mut store = SumStore::new();

    println!("Initial stored sum: {}", store.get_sum());

    // Attempt by non-admin
    println!("Attempting to set sum as User...");
    match store.set_sum(Role::User, 5, 10) {
        Ok(sum) => println!("User set sum successfully: {}", sum),
        Err(err) => println!("User failed to set sum: {:?}", err),
    }

    println!("Stored sum after user attempt: {}", store.get_sum());

    // Attempt by admin
    println!("Attempting to set sum as Admin...");
    match store.set_sum(Role::Admin, 5, 10) {
        Ok(sum) => println!("Admin set sum successfully: {}", sum),
        Err(err) => println!("Admin failed to set sum: {:?}", err),
    }

    println!("Final stored sum (readable by anyone): {}", store.get_sum());
}
