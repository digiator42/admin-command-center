use bcrypt::{hash, BcryptError};

pub fn verify_password(password: &str, hash: &str) -> bool {
    bcrypt::verify(password, hash).unwrap_or(false)
}

/// Bcrypt hash with a cost of 12 (~100-300ms) to resist brute-force attacks.
pub fn generate_hash(plain_text: &str) -> Result<String, BcryptError> {
    hash(plain_text, 12)
}
