//! # State management para AEGIS RWA
//!
//! Definición de estructuras de estado y claves de almacenamiento

use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::{Item, Map};

/// Configuración del contrato
#[cw_serde]
pub struct Config {
    /// Nombre del token
    pub name: String,
    /// Símbolo del token
    pub symbol: String,
    /// Decimales
    pub decimals: u8,
    /// Suministro total actual
    pub total_supply: Uint128,
    /// Dirección del administrador
    pub admin: Addr,
    /// Porcentaje de tokens bloqueados por KYC
    pub kyc_locked_percentage: u8,
    /// Dirección de compliance admin
    pub compliance_admin: Addr,
    /// Descripción del token (para CW20 Metadata)
    pub description: String,
    /// URI del token (opcional, metadata off-chain)
    pub token_uri: Option<String>,
    /// Cap opcional de mint (None = unlimited)
    pub mint_cap: Option<Uint128>,
    /// TTL para KYC en segundos (None = nunca expira)
    pub kyc_ttl_seconds: Option<u64>,
    /// TTL para AML en segundos (None = nunca expira)
    pub aml_ttl_seconds: Option<u64>,
}

/// Estado de compliance de una dirección
#[cw_serde]
pub struct ComplianceStatus {
    /// Dirección verificada
    pub address: String,
    /// KYC verificado
    pub kyc_verified: bool,
    /// AML verificado
    pub aml_verified: bool,
    /// Timestamp de última verificación
    pub last_verified_at: Option<u64>,
    /// Proof hash de KYC (solo hash, no PII)
    pub kyc_proof_hash: Option<String>,
    /// Proof hash de AML
    pub aml_proof_hash: Option<String>,
    /// Expiry para KYC (None = nunca expira)
    pub kyc_expiry: Option<u64>,
    /// Expiry para AML (None = nunca expira)
    pub aml_expiry: Option<u64>,
}

impl ComplianceStatus {
    /// Crear default ComplianceStatus para una dirección
    ///
    /// Esto evita duplicación de código al crear defaults para addresses.
    ///
    /// **Spanish:** Crea una nueva instancia de ComplianceStatus sin verificaciones iniciales,
    /// útil para inicializar nuevos usuarios en el sistema de compliance.
    ///
    /// # Arguments
    /// * `address` - Address de la dirección
    ///
    /// # Returns
    /// * `ComplianceStatus` - Instancia inicializada sin verificaciones (kyc_verified: false, aml_verified: false)
    ///
    /// **Spanish Use Case:** Llamar desde `update_compliance_status` para crear un nuevo registro
    /// cuando una dirección no tiene estado de compliance registrado.
    pub fn default_for(address: &str) -> Self {
        Self {
            address: address.to_string(),
            kyc_verified: false,
            aml_verified: false,
            last_verified_at: None,
            kyc_proof_hash: None,
            aml_proof_hash: None,
            kyc_expiry: None,
            aml_expiry: None,
        }
    }
}

/// Balance de una dirección
#[cw_serde]
pub struct BalanceInfo {
    /// Dirección del holder
    pub address: String,
    /// Balance total
    pub balance: Uint128,
    /// Balance bloqueado por KYC
    pub kyc_locked: Uint128,
    /// Balance disponible para transferir
    pub available: Uint128,
}

/// Allowance info (CW20-Baseline)
/// Información de allowance para acceso autorizado de spender
#[cw_serde]
pub struct AllowanceInfo {
    /// Amount autorizado
    pub amount: Uint128,
    /// Expiry opcional (AtHeight, AtTime, o Never)
    pub expires: Option<cw20::Expiration>,
}

impl AllowanceInfo {
    /// Crear nuevo AllowanceInfo
    pub fn new(amount: Uint128, expires: Option<cw20::Expiration>) -> Self {
        Self { amount, expires }
    }

    /// Crear default AllowanceInfo para un spender (sin allowance)
    pub fn default_for_spender(_spender: &str) -> Self {
        Self {
            amount: Uint128::zero(),
            expires: None,
        }
    }
}

/// Claves de almacenamiento
pub const CONFIG: Item<Config> = Item::new("config");
pub const COMPLIANCE_STATUS: Map<Addr, ComplianceStatus> = Map::new("compliance");
pub const BALANCES: Map<Addr, Uint128> = Map::new("balances");
pub const ALLOWANCES: Map<(Addr, Addr), AllowanceInfo> = Map::new("allowances");
pub const PAUSED: Item<bool> = Item::new("paused");

// Event storage para queries de indexers
// Usamos simple tuple (u64, u64) para (event_id, timestamp)
pub const TRANSFER_EVENTS: Map<(u64, u64), ()> = Map::new("transfer_events");
pub const MINT_EVENTS: Map<(u64, u64), ()> = Map::new("mint_events");
pub const BURN_EVENTS: Map<(u64, u64), ()> = Map::new("burn_events");
pub const NEXT_EVENT_ID: Item<u64> = Item::new("next_event_id");
