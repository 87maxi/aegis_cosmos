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
    },
    /// Registrar nueva clave de verificación
    RegisterVerificationKey {
        /// Version del algoritmo
        algorithm_version: String,
        /// Clave de verificación (base64)
        verification_key: String,
        /// Algoritmo usado (ed25519, dilithium, etc.)
        algorithm_name: String,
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
}

/// Info del contrato
#[cw_serde]
pub struct InfoResponse {
    /// Versión de algoritmo por defecto
    pub default_algorithm_version: String,
    /// Total de claves registradas
    pub total_registered: u64,
}

/// Mensaje de migración para upgrades del contrato
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}
