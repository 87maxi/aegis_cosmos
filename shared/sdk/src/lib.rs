//! # AEGIS SDK
//!
//! SDK multi-cadena para interoperabilidad entre Cosmos y Solana

#![deny(missing_docs)]
#![deny(clippy::all)]

/// Versión de la SDK
pub const SDK_VERSION: &str = "0.1.0";

/// Multi-chain client configuration
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// Cosmos RPC URL
    pub cosmos_rpc_url: String,
    /// Solana RPC URL
    pub solana_rpc_url: String,
    /// Secret Network URL
    pub secret_network_url: Option<String>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            cosmos_rpc_url: std::env::var("COSMOS_RPC_URL")
                .unwrap_or_else(|_| "https://rpc.juno.itastaker.com".to_string()),
            solana_rpc_url: std::env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
            secret_network_url: std::env::var("SECRET_NETWORK_URL").ok(),
        }
    }
}
