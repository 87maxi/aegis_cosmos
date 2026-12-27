//! # Messages para el contrato AEGIS ZK Verifier

use cosmwasm_schema::{cw_serde, QueryResponses};

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Clave de verificación por defecto (base64)
    pub default_verification_key: Option<String>,
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
}

/// Tipos de circuitos ZK soportados
#[cw_serde]
pub enum ZKProofType {
    /// Prueba de inclusión en Merkle tree (KYC approved)
    KycInclusionProof,
    /// Prueba de edad (mayor de 18 sin revelar fecha nacimiento)
    AgeVerification,
    /// Prueba de jurisdicción permitida
    JurisdictionProof,
    /// Prueba de no sancionado (OFAC/AML check)
    SanctionsCheckProof,
    /// Prueba de credential válido
    CredentialValidityProof,
    /// Prueba de balance mínimo (para token RWA)
    BalanceThresholdProof,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Verificar prueba ZK
    VerifyProof {
        /// Proof base64
        proof: String,
        /// Inputs de la prueba (base64)
        inputs: Vec<String>,
        /// Version del algoritmo
        algorithm_version: String,
        /// Tipo de circuito ZK
        proof_type: ZKProofType,
    },
    /// Registrar nueva clave de verificación
    RegisterVerificationKey {
        /// Version del algoritmo
        algorithm_version: String,
        /// Clave de verificación (base64)
        verification_key: String,
        /// Algoritmo usado (ed25519, dilithium, etc.)
        algorithm_name: String,
        /// Tipo de circuito ZK soportado
        proof_type: ZKProofType,
    },
    /// Actualizar clave de verificación
    UpdateVerificationKey {
        /// Version del algoritmo
        algorithm_version: String,
        /// Nueva clave de verificación (base64)
        verification_key: String,
    },
    /// Actualizar key por defecto
    UpdateDefaultKey {
        /// Versión por defecto
        algorithm_version: String,
    },
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// Prueba verificada exitosamente
    ProofVerified {
        /// Timestamp de verificación
        timestamp: u64,
        /// Version del algoritmo
        algorithm_version: String,
        /// Tipo de prueba
        proof_type: ZKProofType,
    },
    /// Clave registrada
    KeyRegistered {
        /// Version del algoritmo
        algorithm_version: String,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Clave de verificación para version
    #[returns(Option<String>)]
    VerificationKey { algorithm_version: String },
    /// Lista de claves registradas
    #[returns(Vec<String>)]
    RegisteredAlgorithms {},
    /// Info del contrato
    #[returns(InfoResponse)]
    Info {},
    /// Stats de verificaciones
    #[returns(VerificationStatsResponse)]
    Stats {},
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
    /// Total de claves registradas
    pub total_registered: u64,
}

/// Stats de verificaciones
#[cw_serde]
pub struct VerificationStatsResponse {
    /// Total de verificaciones exitosas
    pub total_verified: u64,
    /// Total de verificaciones fallidas
    pub total_failed: u64,
    /// Verificaciones por tipo
    pub by_type: Vec<ProofTypeStats>,
}

/// Stats por tipo de prueba
#[cw_serde]
pub struct ProofTypeStats {
    /// Tipo de prueba
    pub proof_type: ZKProofType,
    /// Total de pruebas de este tipo
    pub total: u64,
    /// Exitosas
    pub verified: u64,
    /// Fallidas
    pub failed: u64,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}
