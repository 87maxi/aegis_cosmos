# Tests para el circuito AEGIS ZK
# Estos tests validan la funcionalidad del circuito Noir

use aegis_zk::main;
use aegis_zk::{AegisCredential, PublicInputs};

/// Test 1: Credencial válida - verificación exitosa
#[test]
fn test_valid_credential_verification() {
    let credential = AegisCredential {
        document_hash: [0x01; 32],
        verification_timestamp: 1703000000,
        algorithm_version: 1,
        encrypted_pii: 12345,
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs = main(credential);
    
    assert(public_inputs.document_hash == [0x01; 32], "Documento hash mismatch");
    assert(public_inputs.verification_timestamp == 1703000000, "Timestamp mismatch");
    assert(public_inputs.algorithm_version == 1, "Algorithm version mismatch");
    println!("✓ Credencial válida verificada exitosamente");
}

/// Test 2: Algoritmo de versión inválido - debería fallar
#[test]
#[should_panic(expected = "Algoritmo de verificación no soportado")]
fn test_invalid_algorithm_version() {
    let credential = AegisCredential {
        document_hash: [0x02; 32],
        verification_timestamp: 1703000000,
        algorithm_version: 10, // Inválido (mayor que 3)
        encrypted_pii: 67890,
        issuer_signature: [0x00; 64],
    };
    
    let _public_inputs = main(credential);
}

/// Test 3: Hash de documento vacío - debería fallar
#[test]
#[should_panic(expected = "Hash de documento vacío")]
fn test_empty_document_hash() {
    let credential = AegisCredential {
        document_hash: [0x00; 32], // Vacío
        verification_timestamp: 1703000000,
        algorithm_version: 1,
        encrypted_pii: 11111,
        issuer_signature: [0x00; 64],
    };
    
    let _public_inputs = main(credential);
}

/// Test 4: Timestamp del futuro - debería fallar
#[test]
#[should_panic(expected = "Timestamp inválido")]
fn test_future_timestamp() {
    let credential = AegisCredential {
        document_hash: [0x03; 32],
        verification_timestamp: 9999999999, // Muy futuro
        algorithm_version: 1,
        encrypted_pii: 22222,
        issuer_signature: [0x00; 64],
    };
    
    let _public_inputs = main(credential);
}

/// Test 5: Nullifier único - verificar que diferentes PII generan diferentes nullifiers
#[test]
fn test_unique_nullifiers() {
    let credential1 = AegisCredential {
        document_hash: [0x04; 32],
        verification_timestamp: 1703000000,
        algorithm_version: 1,
        encrypted_pii: 100,
        issuer_signature: [0x00; 64],
    };
    
    let credential2 = AegisCredential {
        document_hash: [0x04; 32], // Mismo documento
        verification_timestamp: 1703000000,
        algorithm_version: 1,
        encrypted_pii: 200, // Diferente PII
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs1 = main(credential1);
    let public_inputs2 = main(credential2);
    
    // Los nullifier hashes deberían ser diferentes
    assert(
        public_inputs1.nullifier_hash != public_inputs2.nullifier_hash,
        "Nullifiers deberían ser únicos para diferentes PII"
    );
    println!("✓ Nullifiers únicos generados exitosamente");
}

/// Test 6: Mismo PII, mismo nullifier - determinismo
#[test]
fn test_deterministic_nullifiers() {
    let credential1 = AegisCredential {
        document_hash: [0x05; 32],
        verification_timestamp: 1703000001,
        algorithm_version: 2,
        encrypted_pii: 300,
        issuer_signature: [0x00; 64],
    };
    
    let credential2 = AegisCredential {
        document_hash: [0x05; 32],
        verification_timestamp: 1703000001,
        algorithm_version: 2,
        encrypted_pii: 300,
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs1 = main(credential1);
    let public_inputs2 = main(credential2);
    
    // Los nullifier hashes deberían ser idénticos
    assert_eq!(
        public_inputs1.nullifier_hash,
        public_inputs2.nullifier_hash,
        "Nullifiers deberían ser determinísticos"
    );
    println!("✓ Nullifiers determinísticos verificados");
}

/// Test 7: Versión de algoritmo 0 - válido
#[test]
fn test_algorithm_version_zero() {
    let credential = AegisCredential {
        document_hash: [0x06; 32],
        verification_timestamp: 1703000002,
        algorithm_version: 0, // Versión 0 es válida
        encrypted_pii: 400,
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs = main(credential);
    assert(public_inputs.algorithm_version == 0, "Algorithm version should be 0");
    println!("✓ Versión de algoritmo 0 es válida");
}

/// Test 8: Versión de algoritmo 3 - límite válido
#[test]
fn test_algorithm_version_three() {
    let credential = AegisCredential {
        document_hash: [0x07; 32],
        verification_timestamp: 1703000003,
        algorithm_version: 3, // Límite superior
        encrypted_pii: 500,
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs = main(credential);
    assert(public_inputs.algorithm_version == 3, "Algorithm version should be 3");
    println!("✓ Versión de algoritmo 3 es límite válido");
}

/// Test 9: Timestamp mínimo - válido
#[test]
fn test_min_timestamp() {
    let credential = AegisCredential {
        document_hash: [0x08; 32],
        verification_timestamp: 0, // Timestamp mínimo
        algorithm_version: 1,
        encrypted_pii: 600,
        issuer_signature: [0x00; 64],
    };
    
    let public_inputs = main(credential);
    assert(public_inputs.verification_timestamp == 0, "Min timestamp valid");
    println!("✓ Timestamp mínimo es válido");
}

/// Test 10: Firma inválida - debería fallar en verificación
#[test]
#[should_panic(expected = "Firma del emisor inválida")]
fn test_invalid_signature() {
    let credential = AegisCredential {
        document_hash: [0x09; 32],
        verification_timestamp: 1703000004,
        algorithm_version: 1,
        encrypted_pii: 700,
        issuer_signature: [0xFF; 64], // Firma inválida
    };
    
    let _public_inputs = main(credential);
}

println!("🧪 Ejecutando tests del circuito AEGIS ZK...");
println!("Total tests: {}", 10);
