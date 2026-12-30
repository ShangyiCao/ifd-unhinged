//! Everything about storing and checking passwords, in one place.
//! Passwords are never stored: only an Argon2 hash of them.

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash};

use crate::error::AppError;

/// The rule for new passwords, for sign-up and for changing the password.
pub fn valid(password: &str) -> bool {
    let length = password.chars().count();
    (8..=200).contains(&length)
}

/// Makes the Argon2 hash that gets stored instead of the password.
pub fn hash(password: &str) -> Result<String, AppError> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

/// Checks a password against a stored hash.
pub fn matches(stored_hash: &str, password: &str) -> Result<bool, AppError> {
    let stored = PasswordHash::new(stored_hash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &stored)
        .is_ok())
}
