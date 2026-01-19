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

    /// Create a new store with an existing sum (e.g., loaded from disk).
    /// This initializes state (not a privileged mutation), so it does not require admin access.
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

        // Ensure state wasn't modified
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

        // Getter doesn't require a role at all, so "anyone" can call it.
        assert_eq!(store.get_sum(), 3);

        // Even if a non-admin fails to set, they can still read.
        let _ = store.set_sum(Role::User, 100, 200);
        assert_eq!(store.get_sum(), 3);
    }

    #[test]
    fn with_sum_initializes_store_correctly() {
        let store = SumStore::with_sum(99);
        assert_eq!(store.get_sum(), 99);
    }

    #[test]
    fn with_sum_does_not_require_admin() {
        let store = SumStore::with_sum(-10);
        assert_eq!(store.get_sum(), -10);
    }
}
