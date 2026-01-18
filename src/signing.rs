//! URL Signing module for secure image requests.
//!
//! Prevents abuse by requiring HMAC-SHA256 signed URLs.
//!
//! # Configuration
//! - `IMGSVC_KEY`: Hex-encoded secret key (required in production)
//! - `IMGSVC_SALT`: Hex-encoded salt (optional, for extra security)
//! - `IMGSVC_INSECURE`: Set to "true" to bypass signing (development only)

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::env;

type HmacSha256 = Hmac<Sha256>;

/// Configuration for URL signing
#[derive(Clone)]
pub struct SigningConfig {
    /// Secret key for HMAC
    key: Option<Vec<u8>>,
    /// Optional salt
    salt: Option<Vec<u8>>,
    /// Allow unsigned requests (development mode)
    insecure: bool,
}

impl SigningConfig {
    /// Create signing config from environment variables
    pub fn from_env() -> Self {
        let insecure = env::var("IMGSVC_INSECURE")
            .map(|v| v.to_lowercase() == "true")
            .unwrap_or(false);

        let key = env::var("IMGSVC_KEY")
            .ok()
            .and_then(|k| hex::decode(&k).ok());

        let salt = env::var("IMGSVC_SALT")
            .ok()
            .and_then(|s| hex::decode(&s).ok());

        Self { key, salt, insecure }
    }

    /// Check if signing is enabled
    pub fn is_enabled(&self) -> bool {
        !self.insecure && self.key.is_some()
    }

    /// Generate signature for a path
    pub fn sign(&self, path: &str) -> Option<String> {
        let key = self.key.as_ref()?;
        
        let mut mac = HmacSha256::new_from_slice(key)
            .expect("HMAC can take key of any size");

        // Include salt if present
        if let Some(salt) = &self.salt {
            mac.update(salt);
        }
        
        mac.update(path.as_bytes());
        
        let result = mac.finalize();
        let signature = URL_SAFE_NO_PAD.encode(result.into_bytes());
        
        Some(signature)
    }

    /// Verify a signature for a path
    pub fn verify(&self, path: &str, signature: &str) -> bool {
        // If insecure mode, always pass
        if self.insecure {
            return true;
        }

        // If no key configured, reject all
        let Some(key) = &self.key else {
            return false;
        };

        let mut mac = HmacSha256::new_from_slice(key)
            .expect("HMAC can take key of any size");

        if let Some(salt) = &self.salt {
            mac.update(salt);
        }
        
        mac.update(path.as_bytes());

        // Decode provided signature
        let Ok(provided_sig) = URL_SAFE_NO_PAD.decode(signature) else {
            return false;
        };

        // Constant-time comparison
        mac.verify_slice(&provided_sig).is_ok()
    }
}

impl Default for SigningConfig {
    fn default() -> Self {
        Self::from_env()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> SigningConfig {
        SigningConfig {
            key: Some(hex::decode("deadbeef").unwrap()),
            salt: Some(hex::decode("cafebabe").unwrap()),
            insecure: false,
        }
    }

    #[test]
    fn test_sign_and_verify() {
        let config = test_config();
        let path = "/process?url=https://example.com/image.jpg&w=200";
        
        let signature = config.sign(path).unwrap();
        assert!(config.verify(path, &signature));
    }

    #[test]
    fn test_verify_fails_wrong_signature() {
        let config = test_config();
        let path = "/process?url=https://example.com/image.jpg&w=200";
        
        assert!(!config.verify(path, "wrong_signature"));
    }

    #[test]
    fn test_verify_fails_modified_path() {
        let config = test_config();
        let path = "/process?url=https://example.com/image.jpg&w=200";
        let modified_path = "/process?url=https://example.com/image.jpg&w=999";
        
        let signature = config.sign(path).unwrap();
        assert!(!config.verify(modified_path, &signature));
    }

    #[test]
    fn test_insecure_mode_bypasses_verification() {
        let config = SigningConfig {
            key: None,
            salt: None,
            insecure: true,
        };
        
        assert!(config.verify("/any/path", "any_signature"));
    }

    #[test]
    fn test_no_key_rejects_all() {
        let config = SigningConfig {
            key: None,
            salt: None,
            insecure: false,
        };
        
        assert!(!config.verify("/any/path", "any_signature"));
    }

    #[test]
    fn test_signature_is_url_safe() {
        let config = test_config();
        let path = "/process?url=https://example.com/image.jpg";
        
        let signature = config.sign(path).unwrap();
        
        // Should not contain URL-unsafe characters
        assert!(!signature.contains('+'));
        assert!(!signature.contains('/'));
        assert!(!signature.contains('='));
    }

    #[test]
    fn test_different_keys_produce_different_signatures() {
        let config1 = SigningConfig {
            key: Some(hex::decode("deadbeef").unwrap()),
            salt: None,
            insecure: false,
        };
        let config2 = SigningConfig {
            key: Some(hex::decode("cafebabe").unwrap()),
            salt: None,
            insecure: false,
        };
        
        let path = "/process?url=https://example.com/image.jpg";
        
        assert_ne!(config1.sign(path), config2.sign(path));
    }
}
