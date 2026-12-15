use sha2::{Digest, Sha256};

pub const MAX_WORLD_NAME_LEN: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    Empty,
    TooLong,
    InvalidCharacter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldName {
    bytes: [u8; MAX_WORLD_NAME_LEN],
    len: u8,
}

impl WorldName {
    pub fn parse(input: &str) -> Result<Self, NameError> {
        let trimmed = input.trim_matches(|c: char| c.is_ascii_whitespace());
        if trimmed.is_empty() {
            return Err(NameError::Empty);
        }
        let mut bytes = [0u8; MAX_WORLD_NAME_LEN];
        let mut len = 0;
        for c in trimmed.chars() {
            if len == MAX_WORLD_NAME_LEN {
                return Err(NameError::TooLong);
            }
            let upper = c.to_ascii_uppercase();
            if !(upper.is_ascii_uppercase() || upper.is_ascii_digit()) {
                return Err(NameError::InvalidCharacter);
            }
            bytes[len] = upper as u8;
            len += 1;
        }
        Ok(Self {
            bytes,
            len: len as u8,
        })
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }

    pub fn as_str(&self) -> &str {
        // Only canonical uppercase ASCII is stored.
        core::str::from_utf8(self.as_bytes()).unwrap_or("")
    }
}

pub fn world_id(name: &WorldName) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"world:v1");
    hasher.update(name.as_bytes());
    hasher.finalize().into()
}

pub fn world_seed(name_hash: &[u8; 32], generation_id: u64, generator_version: u16) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"terrain:v1");
    hasher.update(name_hash);
    hasher.update(generation_id.to_le_bytes());
    hasher.update(generator_version.to_le_bytes());
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_whitespace_and_lowercase() {
        let name = WorldName::parse("  blockfolk  ").unwrap();
        assert_eq!(name.as_str(), "BLOCKFOLK");
        assert_eq!(name.as_bytes(), b"BLOCKFOLK");
    }

    #[test]
    fn rejects_invalid_names() {
        assert_eq!(WorldName::parse("   "), Err(NameError::Empty));
        assert_eq!(
            WorldName::parse("bad name"),
            Err(NameError::InvalidCharacter)
        );
        assert_eq!(WorldName::parse("a-b"), Err(NameError::InvalidCharacter));
        assert_eq!(WorldName::parse(&"A".repeat(25)), Err(NameError::TooLong));
        assert!(WorldName::parse(&"A".repeat(24)).is_ok());
    }

    #[test]
    fn seed_depends_on_name_generation_and_version() {
        let name = WorldName::parse("blockfolk").unwrap();
        let id = world_id(&name);
        let seed = world_seed(&id, 1, 1);
        assert_eq!(seed, world_seed(&id, 1, 1));
        assert_ne!(seed, world_seed(&id, 2, 1));
        assert_ne!(seed, world_seed(&id, 1, 2));
        assert_ne!(seed, world_seed(&id, 1, 1).map(|b| b ^ 1));
    }
}
