//! # AEGIS Crypto Library
//!
//! Utilidades criptográficas compartidas para todo el proyecto

use ed25519_dalek::{Signature, Signer, SigningKey};
use hex::{decode, encode};
use rand::prelude::*;
use serde::{Deserialize, Serialize};

/// Longitud de firma Ed25519
pub const ED25519_SIGNATURE_LENGTH: usize = 64;

/// Longitud de hash SHA-256
pub const SHA256_LENGTH: usize = 32;

/// Longitud de hash SHA3-256
pub const SHA3_256_LENGTH: usize = 32;

/// Error types para operaciones criptográficas
#[derive(Debug, Clone, PartialEq)]
pub enum CryptoError {
    /// Key inválida
    InvalidKey(String),
    /// Signature inválida
    InvalidSignature(String),
    /// Hash error
    HashError(String),
    /// Decoding error
    DecodeError(String),
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            CryptoError::InvalidKey(msg) => write!(f, "Invalid key: {}", msg),
            CryptoError::InvalidSignature(msg) => write!(f, "Invalid signature: {}", msg),
            CryptoError::HashError(msg) => write!(f, "Hash error: {}", msg),
            CryptoError::DecodeError(msg) => write!(f, "Decode error: {}", msg),
        }
    }
}

impl std::error::Error for CryptoError {}

/// Tipo alias para SigningKey (Ed25519)
pub type SigningKeyWrapper = SigningKey;

/// Generar nuevo par de claves Ed25519
pub fn generate_keypair() -> (SigningKeyWrapper, [u8; 32]) {
    let mut rng = rand::thread_rng();
    let rng_seed: [u8; 64] = core::array::from_fn(|_| rng.gen());
    let keypair = SigningKey::from_keypair_bytes(&rng_seed).expect("Failed to generate keypair");
    let secret_bytes = keypair.to_bytes();
    (keypair, secret_bytes)
}

/// Crear SigningKey desde secret key bytes
pub fn keypair_from_bytes(bytes: &[u8]) -> Result<SigningKeyWrapper, CryptoError> {
    if bytes.len() != 32 {
        return Err(CryptoError::InvalidKey("Key must be 32 bytes".to_string()));
    }
    let mut seed = [0u8; 64];
    seed[0..32].copy_from_slice(bytes);
    let keypair = SigningKey::from_keypair_bytes(&seed)
        .map_err(|e| CryptoError::InvalidKey(format!("Failed to create signing key: {}", e)))?;
    Ok(keypair)
}

/// Firmar mensaje con Ed25519
pub fn sign_message(key: &SigningKeyWrapper, message: &[u8]) -> Signature {
    key.sign(message)
}

/// Verificar signature Ed25519
pub fn verify_signature(
    key: &SigningKeyWrapper,
    message: &[u8],
    signature: &Signature,
) -> Result<(), CryptoError> {
    key.verify(message, signature)
        .map_err(|e| CryptoError::InvalidSignature(format!("Signature verification failed: {}", e)))
}

/// Compute SHA-256 hash
pub fn hash_sha256(data: &[u8]) -> [u8; SHA256_LENGTH] {
    use sha2::Digest;
    let hash = sha2::Sha256::digest(data);
    hash.into()
}

/// Compute SHA3-256 hash
pub fn hash_sha3_256(data: &[u8]) -> [u8; SHA3_256_LENGTH] {
    use sha3::Digest;
    let hash = sha3::Sha3_256::digest(data);
    hash.into()
}

/// Encode bytes a hex string
pub fn encode_hex(data: &[u8]) -> String {
    encode(data)
}

/// Decode hex string to bytes
pub fn decode_hex(s: &str) -> Result<Vec<u8>, CryptoError> {
    decode(s).map_err(|e| CryptoError::DecodeError(format!("Hex decode error: {}", e)))
}

/// Encode bytes a base64 string
pub fn encode_base64(data: &[u8]) -> String {
    use base64::{engine::general_purpose, Engine};
    general_purpose::STANDARD.encode(data)
}

/// Decode base64 string to bytes
pub fn decode_base64(s: &str) -> Result<Vec<u8>, CryptoError> {
    use base64::{engine::general_purpose, Engine};
    general_purpose::STANDARD
        .decode(s)
        .map_err(|e| CryptoError::DecodeError(format!("Base64 decode error: {}", e)))
}

/// Serializar a JSON con hex encoding
pub fn serialize_to_json_hex<T: Serialize>(value: &T) -> Result<String, CryptoError> {
    use serde_json::to_string;
    to_string(value).map_err(|e| CryptoError::HashError(format!("JSON serialization error: {}", e)))
}

/// Deserialize from JSON hex
pub fn deserialize_from_json_hex<T: for<'de> Deserialize<'de>>(
    json: &str,
) -> Result<T, CryptoError> {
    use serde_json::from_str;
    from_str(json).map_err(|e| CryptoError::HashError(format!("JSON deserialization error: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let (key, _secret) = generate_keypair();
        assert!(!key.verifying_key().as_ref().is_empty());
    }

    #[test]
    fn test_sign_verify() {
        let (key, _secret) = generate_keypair();
        let message = b"test message";
        let signature = sign_message(&key, message);

        assert!(verify_signature(&key, message, &signature).is_ok());

        let wrong_message = b"wrong message";
        assert!(verify_signature(&key, wrong_message, &signature).is_err());
    }

    #[test]
    fn test_hash_sha256() {
        let data = b"test";
        let hash = hash_sha256(data);
        assert_eq!(hash.len(), SHA256_LENGTH);

        // Known test vector
        let expected =
            hex::decode("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
                .unwrap();
        assert_eq!(&hash[..], &expected[..]);
    }

    #[test]
    fn test_hash_sha3_256() {
        let data = b"test";
        let hash = hash_sha3_256(data);
        assert_eq!(hash.len(), SHA3_256_LENGTH);
    }

    #[test]
    fn test_encode_decode_hex() {
        let data = b"test data";
        let encoded = encode_hex(data);
        let decoded = decode_hex(&encoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_encode_decode_base64() {
        let data = b"test data";
        let encoded = encode_base64(data);
        let decoded = decode_base64(&encoded).unwrap();
        assert_eq!(decoded, data);
    }
}
