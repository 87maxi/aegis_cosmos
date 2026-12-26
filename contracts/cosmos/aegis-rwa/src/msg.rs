//! # Messages para el contrato AEGIS RWA
//!
//! Define los mensajes de ejecución e instrucción para el contrato

use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Binary, Uint128};
use cw20::AllowanceResponse;

/// Inicialización del contrato
#[cw_serde]
pub struct InstantiateMsg {
    /// Nombre del token RWA
    pub name: String,
    /// Símbolo del token
    pub symbol: String,
    /// Decimales del token
    pub decimals: u8,
    /// Suministro inicial
    pub initial_supply: Uint128,
    /// Dirección del holder inicial
    pub holder: String,
    /// Dirección del administrator (multisig)
    pub admin: String,
    /// Porcentaje de bloqueo para KYC/AML (0-100)
    pub kyc_locked_percentage: u8,
    /// Dirección de compliance admin
    pub compliance_admin: String,
    /// Time-to-live para KYC en segundos (None = nunca expira)
    pub kyc_ttl_seconds: Option<u64>,
    /// Time-to-live para AML en segundos (None = nunca expira)
    pub aml_ttl_seconds: Option<u64>,
    /// Descripción del token (opcional)
    pub description: Option<String>,
    /// URI de metadata del token (opcional)
    pub token_uri: Option<String>,
    /// Cap opcional de mint (None = unlimited)
    pub mint_cap: Option<Uint128>,
}

/// Ejecución del contrato
#[cw_serde]
pub enum ExecuteMsg {
    /// Transferir tokens
    Transfer {
        /// Destinatario
        recipient: String,
        /// Cantidad a transferir
        amount: Uint128,
    },
    /// Enviar tokens a otro contrato
    ///
    /// Similar a CW20 Send, permite transferir tokens a un contrato diferente
    /// con un mensaje opcional para llamadas cruzadas.
    Send {
        /// Contrato destinatario
        contract: String,
        /// Amount a enviar
        amount: Uint128,
        /// Data opcional como binary para el contrato destinatario
        msg: Option<Binary>,
    },
    /// Aumentar balance
    Mint {
        /// Destinatario del mint
        recipient: String,
        /// Cantidad a mintear
        amount: Uint128,
    },
    /// Quemar tokens
    Burn {
        /// Cantidad a quemar
        amount: Uint128,
    },
    /// Pausar/Deshacer pausa del contrato
    Pause {
        /// Pausar o deshacer pausa
        pause: bool,
    },
    /// Actualizar configuración de KYC
    UpdateKycConfig {
        /// Nuevo porcentaje de bloqueo
        kyc_locked_percentage: u8,
    },
    /// Verificar compliance de una dirección
    VerifyCompliance {
        /// Dirección a verificar
        address: String,
        /// Proof de KYC
        kyc_proof: Option<String>,
        /// Proof de AML
        aml_proof: Option<String>,
        /// Expiry en segundos para KYC (None = nunca expira)
        kyc_expiry_seconds: Option<u64>,
        /// Expiry en segundos para AML (None = nunca expira)
        aml_expiry_seconds: Option<u64>,
    },
    /// Actualizar status de compliance
    UpdateCompliance {
        /// Dirección a actualizar
        address: String,
        /// Nuevo status KYC (None = no cambiar)
        kyc_verified: Option<bool>,
        /// Nuevo status AML (None = no cambiar)
        aml_verified: Option<bool>,
    },
    /// Revocar verificación específica
    RevokeCompliance {
        /// Dirección a revocar
        address: String,
        /// Tipo de verificación a revocar
        verification_type: String, // "kyc" o "aml"
    },
    /// Approve a spender to access `amount` tokens (CW20-Baseline)
    /// Autoriza a un spender para acceder a `amount` tokens
    Approve {
        /// Spender autorizado
        spender: String,
        /// Amount autorizado
        amount: Uint128,
        /// Expiry opcional (None = nunca expira)
        expires: Option<cw20::Expiration>,
    },
    /// Increase allowance to `amount` (CW20-Baseline)
    /// Aumentar allowance existente a `amount`
    IncreaseAllowance {
        /// Spender a aumentar allowance
        spender: String,
        /// Amount a aumentar
        amount: Uint128,
        /// Expiry opcional
        expires: Option<cw20::Expiration>,
    },
    /// Decrease allowance to `amount` (CW20-Baseline)
    /// Disminuir allowance existente en `amount`
    DecreaseAllowance {
        /// Spender a disminuir allowance
        spender: String,
        /// Amount a disminuir
        amount: Uint128,
        /// Expiry opcional
        expires: Option<cw20::Expiration>,
    },
    /// Burn tokens from `sender`'s account (CW20-Baseline)
    /// Quemar tokens de la cuenta de owner (usando allowance)
    BurnFrom {
        /// Owner de los tokens
        owner: String,
        /// Amount a quemar
        amount: Uint128,
    },
}

/// Respuestas de ejecución
#[cw_serde]
pub enum ExecuteResponse {
    /// Transferencia exitosa
    Transfer {
        /// Sender
        from: String,
        /// Recipient
        to: String,
        /// Amount transferido
        amount: Uint128,
        /// Timestamp
        timestamp: u64,
    },
    /// Compliance verificado
    ComplianceVerified {
        /// Dirección verificada
        address: String,
        /// Timestamp de verificación
        timestamp: u64,
    },
}

/// Consultas al contrato
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Balance de una dirección
    #[returns(cosmwasm_std::Uint128)]
    Balance { address: String },
    /// Allowance de un spender
    #[returns(AllowanceResponse)]
    Allowance { owner: String, spender: String },
    /// Información del token
    #[returns(cw20::TokenInfoResponse)]
    TokenInfo {},
    /// Metadata del token (CW20-Baseline)
    #[returns(MetadataResponse)]
    Metadata {},
    /// Minter info (CW20-Baseline)
    #[returns(MinterResponse)]
    Minter {},
    /// Estado de compliance de una dirección
    #[returns(ComplianceStatusResponse)]
    ComplianceStatus { address: String },
    /// Estado pausado del contrato
    #[returns(bool)]
    Paused {},
    /// Configuración de KYC
    #[returns(KycConfigResponse)]
    KycConfig {},
    /// Count de transfer events
    #[returns(TransferEventsCount)]
    TransferEventsCount {},
    /// Count de mint events
    #[returns(MintEventsCount)]
    MintEventsCount {},
    /// Count de burn events
    #[returns(BurnEventsCount)]
    BurnEventsCount {},
}

/// Status de compliance
#[cw_serde]
pub struct ComplianceStatusResponse {
    /// Dirección verificada
    pub address: String,
    /// KYC verificado
    pub kyc_verified: bool,
    /// AML verificado
    pub aml_verified: bool,
    /// Timestamp de última verificación
    pub last_verified_at: Option<u64>,
}

/// Configuración de KYC
#[cw_serde]
pub struct KycConfigResponse {
    /// Porcentaje bloqueado para compliance
    pub kyc_locked_percentage: u8,
    /// Dirección del admin de compliance
    pub compliance_admin: String,
}

/// Respuestas de estado general
#[cw_serde]
pub struct InfoResponse {
    /// Nombre del token
    pub name: String,
    /// Símbolo
    pub symbol: String,
    /// Decimales
    pub decimals: u8,
    /// Suministro total
    pub total_supply: Uint128,
}

/// Metadata del token (CW20-Baseline)
#[cw_serde]
pub struct MetadataResponse {
    /// Descripción del token
    pub description: String,
    /// URI de metadata del token (opcional)
    pub token_uri: Option<String>,
    /// Símbolo del token
    pub symbol: String,
}

/// Info del minter (CW20-Baseline)
#[cw_serde]
pub struct MinterResponse {
    /// Dirección que puede mintear tokens
    pub minter: String,
    /// Cap opcional de mint (None = unlimited)
    pub cap: Option<Uint128>,
}

/// Message de migración (CW20-Baseline compatible)
#[cw_serde]
pub struct MigrateMsg {
    /// Nueva versión del contrato
    pub new_version: String,
}

// ==========================================
// QUERY HOOKS FOR INDEXERS (Simplified)
// ==========================================

/// Count de transfer events
#[cw_serde]
pub struct TransferEventsCount {
    /// Total transfers
    pub total: u64,
    /// Último timestamp
    pub last_timestamp: Option<u64>,
}

/// Count de mint events
#[cw_serde]
pub struct MintEventsCount {
    /// Total mints
    pub total: u64,
    /// Último timestamp
    pub last_timestamp: Option<u64>,
}

/// Count de burn events
#[cw_serde]
pub struct BurnEventsCount {
    /// Total burns
    pub total: u64,
    /// Último timestamp
    pub last_timestamp: Option<u64>,
}
