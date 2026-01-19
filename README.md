# Sum Store (Rust) — Setter/Getter with Access Control & Tests

This project demonstrates a small Rust application designed to evaluate:

- Rust fundamentals
- Functions and state management
- Access control logic
- Unit testing in Rust

The solution is intentionally structured as a **library + binary** to keep business logic clean, testable, and independent from user interaction.

---

## Overview

The core library exposes a simple state container that:

- Stores a single integer sum internally
- Allows **only admin users** to update the stored value
- Allows **any user** to read the stored value
- Enforces access control at the logic layer (not the UI layer)

The binary provides a small interactive CLI to demonstrate usage.

---

## Features

- Admin-only setter function
- Public getter function
- Clear separation between initialization and mutation
- Role-based access control using an enum
- Unit tests validating access control and correctness
- Optional persistence to disk with integrity verification
- Basic concurrency safety for cross-process file access

---

## Design Highlights

### Access Control

Access control is enforced inside the library:

- `Role::Admin` — permitted to update the sum
- `Role::User` — read-only access

This ensures access rules cannot be bypassed by modifying the CLI or caller logic.

---

### State Management

The library distinguishes clearly between:

- **Initialization**
  - `SumStore::new()` initializes the sum to `0`
  - `SumStore::with_sum(value)` initializes state from an external source

- **Mutation**
  - `set_sum(...)` mutates state and is restricted to admin users

This mirrors real-world backend and smart-contract design patterns.

---

### Persistence (Optional Demonstration)

For demonstration purposes, the application persists the stored sum to a local file (`sum.txt`).

- The file is treated as **untrusted input**
- Data is protected using an HMAC-based integrity check
- Tampering with the file is detected at load time
- Persistence logic lives outside the core business logic

This persistence layer is intentionally simple and exists to demonstrate how state hydration could work in a real system.

---

### Concurrency Considerations

File access is guarded using OS-level file locks:

- Shared locks for reads
- Exclusive locks for writes

This ensures correctness when multiple instances of the program are run concurrently on the same machine.

---

## Project Structure

```text
.
├── Cargo.toml
├── sum.txt              # Created at runtime (optional)
└── src
    ├── lib.rs           # Core logic + unit tests
    ├── main.rs          # Interactive CLI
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
- Cryptographic integrity is used only to detect tampering, not for authentication
- Blockchain discussion is conceptual and architectural only

---

## Why This Design

- Keeps business logic deterministic and testable
- Prevents UI-level access control from becoming a security boundary
- Clearly separates initialization from privileged mutation
- Mirrors real-world backend and smart-contract design patterns
- Easy to extend to:
  - APIs
  - Databases
  - Blockchain-based persistence

---

## Future Improvements

If this project were extended beyond a demonstration:

- Replace file-based persistence with a database or blockchain
- Use environment-managed secrets or key management for integrity checks
- Introduce real authentication instead of a role flag
- Expose the library through an API or smart contract interface

Developed by <a href="https://www.linkedin.com/in/athika-fatima/">Athika Fatima</a>
