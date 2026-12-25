//! Password policy and hashing (docs/TECHNICAL.md, Authentication; ADR-009): argon2id with
//! the OWASP Password Storage Cheat Sheet's parameters (19 MiB, 2 iterations, 1 lane).
//! Hashing is CPU-bound: call these from `tokio::task::spawn_blocking`.

use std::sync::OnceLock;

use argon2::{
    Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version,
    password_hash::SaltString,
};

use crate::config::MAX_PASSWORD_LENGTH;

/// OWASP minimum for argon2id: m=19 MiB, t=2, p=1.
const MEMORY_KIB: u32 = 19 * 1024;
const ITERATIONS: u32 = 2;
const LANES: u32 = 1;

fn argon2() -> Argon2<'static> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, LANES, None)
        .expect("the OWASP argon2id parameters are valid");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

/// Why a password is refused at sign-up, as text safe to show, or `None` if it is accepted.
pub fn policy_error(password: &str, min_length: usize) -> Option<String> {
    let length = password.chars().count();
    if length < min_length {
        Some(format!("Use at least {min_length} characters."))
    } else if length > MAX_PASSWORD_LENGTH {
        Some(format!("Use at most {MAX_PASSWORD_LENGTH} characters."))
    } else {
        None
    }
}

/// The argon2id hash of `password` in PHC string format, with a random salt.
pub fn hash(password: &str) -> Result<String, argon2::password_hash::Error> {
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|_| argon2::password_hash::Error::Crypto)?;
    let salt = SaltString::encode_b64(&salt)?;
    Ok(argon2()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

/// Whether `password` matches `stored` (a PHC string). The comparison is constant-time;
/// an unreadable hash counts as a mismatch.
pub fn verify(password: &str, stored: &str) -> bool {
    match PasswordHash::new(stored) {
        Ok(parsed) => argon2()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(e) => {
            tracing::error!(error = %e, "stored password hash is unreadable");
            false
        }
    }
}

/// Does the same work as `verify` against a hash no password matches, so an unknown email
/// takes as long to refuse as a wrong password.
pub fn verify_dummy(password: &str) {
    static DUMMY: OnceLock<Option<String>> = OnceLock::new();
    if let Some(stored) = DUMMY.get_or_init(|| hash("dummy password for timing").ok()) {
        let _ = verify(password, stored);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_counts_characters_not_bytes() {
        assert!(policy_error("123456789", 10).is_some());
        assert_eq!(policy_error("1234567890", 10), None);
        // Ten characters, more than ten bytes.
        assert_eq!(policy_error("éééééééééé", 10), None);
        assert_eq!(
            policy_error("short", 10).unwrap(),
            "Use at least 10 characters."
        );
    }

    #[test]
    fn policy_caps_the_length() {
        let long = "a".repeat(MAX_PASSWORD_LENGTH);
        assert_eq!(policy_error(&long, 10), None);
        assert!(policy_error(&format!("{long}a"), 10).is_some());
    }

    #[test]
    fn hashes_with_argon2id_and_owasp_parameters() {
        let h = hash("correct horse battery").unwrap();
        assert!(
            h.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "unexpected hash format: {h}"
        );
        assert!(!h.contains("correct horse battery"));
        // A fresh salt each time.
        assert_ne!(h, hash("correct horse battery").unwrap());
    }

    #[test]
    fn verifies_only_the_right_password() {
        let h = hash("correct horse battery").unwrap();
        assert!(verify("correct horse battery", &h));
        assert!(!verify("correct horse battery!", &h));
        assert!(!verify("", &h));
        assert!(!verify("correct horse battery", "not a phc string"));
    }
}
