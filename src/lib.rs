// src/lib.rs
/// Role-based access control for calling the setter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Admin,
    User,
}

/// Error returned when access control fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SumError {
    NotAdmin,
}

/// Stores a sum internally. Setter is access-controlled; getter is public.
#[derive(Debug, Default)]
pub struct SumStore {
    stored_sum: i32,
}

impl SumStore {
    /// Create a new store with default sum (0).
    pub fn new() -> Self {
        Self { stored_sum: 0 }
    }

    /// Create a store with an existing sum (e.g. loaded from disk).
    /// This is initialization, not a privileged mutation.
    pub fn with_sum(stored_sum: i32) -> Self {
        Self { stored_sum }
    }

    /// Admin-only setter:
    /// - Accepts two integers
    /// - Adds them
    /// - Stores the result internally
    /// - Returns an error if caller is not admin
    pub fn set_sum(&mut self, role: Role, a: i32, b: i32) -> Result<i32, SumError> {
        if role != Role::Admin {
            return Err(SumError::NotAdmin);
        }
        let sum = a + b;
        self.stored_sum = sum;
        Ok(sum)
    }

    /// Public getter:
    /// - Returns stored sum
    /// - Does not modify state
    pub fn get_sum(&self) -> i32 {
        self.stored_sum
    }
}

/// Persistence helpers (shared/exclusive file locking + tamper-evident MAC).
pub mod persistence {
    use fs2::FileExt;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use std::fs::OpenOptions;
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::path::Path;

    type HmacSha256 = Hmac<Sha256>;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum PersistenceError {
        Io(String),
        InvalidFormat,
        InvalidNumber,
        InvalidMac,
    }

    impl From<std::io::Error> for PersistenceError {
        fn from(e: std::io::Error) -> Self {
            PersistenceError::Io(e.to_string())
        }
    }

    fn compute_mac_hex(secret: &str, sum: i32) -> String {
        let mut mac =
            HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC can take any key size");
        mac.update(&sum.to_le_bytes());
        let bytes = mac.finalize().into_bytes();
        hex::encode(bytes)
    }

    fn serialize(sum: i32, secret: &str) -> String {
        // Versioned format to allow changes later without breaking old files.
        // v1:<sum>:<mac_hex>
        let mac_hex = compute_mac_hex(secret, sum);
        format!("v1:{sum}:{mac_hex}\n")
    }

    fn parse_and_verify(contents: &str, secret: &str) -> Result<i32, PersistenceError> {
        let line = contents.trim();
        if line.is_empty() {
            return Ok(0);
        }

        let mut parts = line.split(':');
        let ver = parts.next().ok_or(PersistenceError::InvalidFormat)?;
        let sum_str = parts.next().ok_or(PersistenceError::InvalidFormat)?;
        let mac_hex = parts.next().ok_or(PersistenceError::InvalidFormat)?;

        if ver != "v1" {
            return Err(PersistenceError::InvalidFormat);
        }

        let sum: i32 = sum_str.parse().map_err(|_| PersistenceError::InvalidNumber)?;
        let expected = compute_mac_hex(secret, sum);

        if mac_hex != expected {
            return Err(PersistenceError::InvalidMac);
        }

        Ok(sum)
    }

    /// Load the sum from `path` under a *shared* file lock:
    /// - Readers do not block other readers
    /// - Writers (exclusive locks) will block readers briefly
    /// - If MAC verification fails, returns InvalidMac (tamper detected)
    pub fn load_sum_locked<P: AsRef<Path>>(
        path: P,
        secret: &str,
    ) -> Result<i32, PersistenceError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        file.lock_shared()?; // shared lock for reads

        let mut contents = String::new();
        file.seek(SeekFrom::Start(0))?;
        file.read_to_string(&mut contents)?;

        parse_and_verify(&contents, secret)
    }

    /// Save the sum to `path` under an *exclusive* file lock:
    /// - Only one writer at a time
    /// - Blocks readers briefly to ensure atomicity
    pub fn save_sum_locked<P: AsRef<Path>>(
        path: P,
        secret: &str,
        sum: i32,
    ) -> Result<(), PersistenceError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        file.lock_exclusive()?; // exclusive lock for writes

        let data = serialize(sum, secret);

        file.set_len(0)?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(data.as_bytes())?;
        file.sync_all()?;

        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn compute_mac_for_test(secret: &str, sum: i32) -> String {
        compute_mac_hex(secret, sum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_can_call_setter_and_update_stored_sum() {
        let mut store = SumStore::new();
        let result = store.set_sum(Role::Admin, 10, 32);
        assert_eq!(result, Ok(42));
        assert_eq!(store.get_sum(), 42);
    }

    #[test]
    fn non_admin_cannot_call_setter() {
        let mut store = SumStore::new();
        let result = store.set_sum(Role::User, 10, 32);
        assert_eq!(result, Err(SumError::NotAdmin));
        assert_eq!(store.get_sum(), 0);
    }

    #[test]
    fn getter_returns_correct_stored_value() {
        let mut store = SumStore::new();
        store.set_sum(Role::Admin, -5, 12).unwrap();
        assert_eq!(store.get_sum(), 7);
    }

    #[test]
    fn getter_is_accessible_regardless_of_user_role() {
        let mut store = SumStore::new();
        store.set_sum(Role::Admin, 1, 2).unwrap();
        assert_eq!(store.get_sum(), 3);

        let _ = store.set_sum(Role::User, 100, 200);
        assert_eq!(store.get_sum(), 3);
    }

    #[test]
    fn with_sum_initializes_store_correctly() {
        let store = SumStore::with_sum(99);
        assert_eq!(store.get_sum(), 99);
    }

    #[test]
    fn mac_changes_when_sum_changes() {
        let s = "secret";
        let a = persistence::compute_mac_for_test(s, 10);
        let b = persistence::compute_mac_for_test(s, 11);
        assert_ne!(a, b);
    }
}
