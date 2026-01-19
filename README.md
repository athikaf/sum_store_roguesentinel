# Sum Store (Rust) — Setter/Getter with Access Control + Unit Tests

This project demonstrates a small Rust module that:

- Stores a sum internally
- Allows only admins to update the stored sum (setter)
- Allows anyone to read the stored sum (getter)
- Includes unit tests for access control and correctness

## Assumptions / Simplifications

- Access control is simulated with a `Role` enum (`Admin` or `User`).
- The stored sum is an `i32` and starts at `0`.

## How to run the tests

From the project root:

```bash
cargo test
```
