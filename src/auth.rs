use std::fmt;
use zeroize::Zeroize;

pub const MAX_PASSWORD_BYTES: usize = 512;

pub struct Password(Vec<u8>);

impl Password {
    pub fn new(text: &str) -> Self {
        let end = text.floor_char_boundary(MAX_PASSWORD_BYTES);
        Self(text.as_bytes()[..end].to_vec())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn wipe(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for Password {
    fn drop(&mut self) {
        self.wipe();
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(***)")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthOutcome {
    Approved,
    Denied,
    Failed(String),
}

pub trait Authenticator: Send {
    fn authenticate(&mut self, password: Password) -> AuthOutcome;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_debug_never_prints_the_secret() {
        let password = Password::new("unit-test-fixture");
        assert_eq!(format!("{password:?}"), "Password(***)");
    }

    #[test]
    fn long_password_is_cut_at_512_bytes() {
        let password = Password::new(&"a".repeat(600));
        assert_eq!(password.as_bytes().len(), MAX_PASSWORD_BYTES);
    }

    #[test]
    fn cut_never_splits_a_character() {
        let password = Password::new(&"€".repeat(200));
        assert!(std::str::from_utf8(password.as_bytes()).is_ok());
        assert!(password.as_bytes().len() <= MAX_PASSWORD_BYTES);
    }

    #[test]
    fn wipe_empties_the_buffer() {
        let mut password = Password::new("unit-test-fixture");
        password.wipe();
        assert!(password.is_empty());
    }

    #[test]
    fn authenticator_trait_has_no_pam_types() {
        let source = include_str!("auth.rs");
        let crate_name = concat!("pam", "_client");
        let non_test = source.split("#[cfg(test)]").next().unwrap();
        assert!(!non_test.contains(crate_name));
    }
}
