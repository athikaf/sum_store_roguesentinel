# Sum Store (Rust) — Setter/Getter with Access Control, CLI & Unit Tests

This project demonstrates a small Rust application that separates **business logic** from **user interaction**, while enforcing **access control**, supporting **state persistence**, and remaining **fully testable**.

The project is structured as a Rust **library + binary**:

- The **library** (`lib.rs`) contains state, access control, and unit tests
- The **binary** (`main.rs`) provides a simple interactive CLI and persistence

---

## Features

- Stores a sum internally
- Admin-only setter to update the stored sum
- Public getter accessible to all users
- Interactive CLI to simulate admin vs non-admin behavior
- Persistence across program runs using a local file
- Unit tests covering:
  - Access control
  - State mutation
  - State initialization

---

## Design Overview

### Access Control

Access control is enforced at the **library level** using a role-based approach:

- `Role::Admin` — allowed to update the sum
- `Role::User` — read-only access

This ensures that even if the CLI logic is modified, unauthorized callers cannot bypass the setter.

---

### State Initialization vs Mutation

The library distinguishes between:

- **Initialization**  
  Performed via constructors:
  - `SumStore::new()` → starts at `0`
  - `SumStore::with_sum(value)` → initializes state from persisted data

- **Mutation**  
  Performed exclusively via the admin-only `set_sum` method

This separation keeps access control explicit and testable.

---

### Persistence

For demonstration purposes, the application persists the stored sum using a local file (`sum.txt`).

- On startup, the value is loaded and used to initialize the store
- On admin updates, the value is written back to disk
- Persistence logic is kept **outside** the core library

---

## Security & Real-World Considerations

### Local File Persistence (Current Implementation)

- `sum.txt` acts as a simple persistence mechanism
- The file is treated as **untrusted input**
- Manual modification of the file is possible and expected in a demo

The library continues to enforce access control for **all runtime mutations** regardless of persistence source.

In production systems, this would be replaced with:

- A database with proper access controls, or
- Cryptographically protected storage (e.g., signatures, HMACs)

---

### Blockchain-Backed State (Real-World Scenario)

If the stored state were sourced from a blockchain rather than a local file:

- State integrity would be enforced by **cryptography and consensus**
- All mutations would execute through smart contract logic
- Arbitrary state modification or “bypassing setters” would not be possible
- Constructors would initialize state once; all subsequent changes would be access-controlled on-chain

This project’s architecture (explicit initialization + restricted mutation) maps cleanly to that model.

---

## Project Structure

```text
.
├── Cargo.toml
├── sum.txt              # Created at runtime (optional)
└── src
    ├── lib.rs           # Core logic + unit tests
    └── main.rs          # Interactive CLI + persistence
```

## How to Run

### Run the application (interactive CLI)

```bash
cargo run
```

You will be prompted to:

- Indicate whether you are an admin (Y/N)
- Enter values (admin only)
- View the current stored sum

---

## Run Unit Tests

```bash
cargo test
```

All access control, initialization, and correctness tests are covered at the library level.

---

## Assumptions & Simplifications

- Access control is simulated using a `Role` enum (`Admin`, `User`)
- The stored sum is an `i32`
- Persistence uses a local file (`sum.txt`) for simplicity
- Blockchain discussion is conceptual and documented for architectural clarity

---

## Why This Design

- Keeps business logic deterministic and testable
- Prevents UI-level access control from becoming a security boundary
- Clearly separates initialization from mutation
- Mirrors real-world backend and smart-contract design patterns
- Easy to extend to:
  - APIs
  - Databases
  - Blockchain-based persistence

---

## Future Improvements

If this project were extended beyond a demonstration:

- Replace file-based persistence with a database or blockchain
- Add cryptographic integrity checks for persisted data
- Introduce real authentication instead of a role flag
- Expose the library through an API or smart contract interface
