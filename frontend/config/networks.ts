// AEGIS Frontend Configuration
// Consolidated configuration from all previous sources
// Environment variables with production-safe defaults

/**
 * Network Configuration - Unified across all blockchain networks
 */
export const NetworkConfig = {
  // Solana Configuration
  SOLANA: {
    RPC_URL: process.env.NEXT_PUBLIC_SOLANA_RPC_URL || '',
    CLUSTER: process.env.NEXT_PUBLIC_SOLANA_CLUSTER || 'devnet',
  },

  // Cosmos Configuration
  COSMOS: {
    RPC_URL: process.env.NEXT_PUBLIC_COSMOS_RPC_URL || '',
    LCD_URL: process.env.NEXT_PUBLIC_COSMOS_LCD_URL || '',
    CHAIN_ID: process.env.NEXT_PUBLIC_COSMOS_CHAIN_ID || '',
  },

  // Secret Network Configuration
  SECRET: {
    URL: process.env.NEXT_PUBLIC_SECRET_NETWORK_URL || '',
  },

  // Juno Network (Optional)
  JUNO: {
    RPC_URL: process.env.NEXT_PUBLIC_JUNO_RPC_URL || '',
    LCD_URL: process.env.NEXT_PUBLIC_JUNO_LCD_URL || '',
    CHAIN_ID: process.env.NEXT_PUBLIC_JUNO_CHAIN_ID || 'juno-1',
  },

  // Stargaze Network (Optional)
  STARGAZE: {
    RPC_URL: process.env.NEXT_PUBLIC_STARGAZE_RPC_URL || '',
    LCD_URL: process.env.NEXT_PUBLIC_STARGAZE_LCD_URL || '',
    CHAIN_ID: process.env.NEXT_PUBLIC_STARGAZE_CHAIN_ID || 'stars-1',
  },

  // Contract Addresses
  CONTRACTS: {
    // Cosmos Contracts
    COSMOS_RWA: process.env.NEXT_PUBLIC_COSMOS_RWA_CONTRACT || '',
    COSMOS_ZK_VERIFIER: process.env.NEXT_PUBLIC_COSMOS_ZK_VERIFIER_CONTRACT || '',
    COSMOS_NULLIFIER: process.env.NEXT_PUBLIC_COSMOS_NULLIFIER_CONTRACT || '',
    COSMOS_GOVERNANCE: process.env.NEXT_PUBLIC_COSMOS_GOVERNANCE_CONTRACT || '',

    // Solana Programs
    SOLANA_CREDENTIAL_ISSUER: process.env.NEXT_PUBLIC_SOLANA_CREDENTIAL_ISSUER || '',
    SOLANA_AML_SCREENING: process.env.NEXT_PUBLIC_SOLANA_AML_SCREENING || '',
    SOLANA_CREDENTIAL_STORE: process.env.NEXT_PUBLIC_SOLANA_CREDENTIAL_STORE || '',
    SOLANA_REVOCATION_REGISTRY: process.env.NEXT_PUBLIC_SOLANA_REVOCATION_REGISTRY || '',
  },
}

/**
 * Application Constants
 */
export const Constants = {
  // Token Configuration
  DEFAULT_DECIMALS: 6,
  MAX_TOKEN_SUPPLY: '1000000000000000', // 1 quadrillion with 6 decimals

  // Retry Configuration
  MAX_RETRY_ATTEMPTS: parseInt(process.env.NEXT_PUBLIC_MAX_RETRY_ATTEMPTS || '3'),
  RETRY_DELAY_MS: 1000,

  // Session Configuration
  SESSION_TIMEOUT: parseInt(process.env.NEXT_PUBLIC_SESSION_TIMEOUT || '1800000'), // 30 minutes
  ZK_PROOF_TIMEOUT: parseInt(process.env.NEXT_PUBLIC_ZK_PROOF_TIMEOUT || '120000'), // 120 seconds

  // UI Configuration
  LOADING_SKELETON_DEBOUNCE: 200,
  TOAST_NOTIFICATION_DURATION: 5000,
}

/**
 * Feature Flags
 */
export const FeatureFlags = {
  DEBUG_MODE: process.env.NEXT_PUBLIC_DEBUG_MODE === 'true',
  WALLET_LOGGING: process.env.NEXT_PUBLIC_WALLET_LOGGING === 'true',
  ZK_PROOF_VERIFICATION: process.env.NEXT_PUBLIC_ZK_PROOF_VERIFICATION === 'true',
  COMPLIANCE_CHECK: process.env.NEXT_PUBLIC_COMPLIANCE_CHECK === 'true',
}

/**
 * Environment Detection
 */
export const Environment = {
  isDevelopment: process.env.NODE_ENV === 'development',
  isProduction: process.env.NODE_ENV === 'production',
  isTest: process.env.NODE_ENV === 'test',
}

/**
 * Helper Functions
 */
export const ConfigUtils = {
  /**
   * Get RPC URL for a specific network
   */
  getRpcUrl(network: 'solana' | 'cosmos' | 'secret' | 'juno' | 'stargaze'): string {
    switch (network) {
      case 'solana':
        return NetworkConfig.SOLANA.RPC_URL
      case 'cosmos':
        return NetworkConfig.COSMOS.RPC_URL
      case 'secret':
        return NetworkConfig.SECRET.URL
      case 'juno':
        return NetworkConfig.JUNO.RPC_URL
      case 'stargaze':
        return NetworkConfig.STARGAZE.RPC_URL
      default:
        throw new Error(`Unknown network: ${network}`)
    }
  },

  /**
   * Get LCD URL for a specific Cosmos network
   */
  getLcdUrl(network: 'cosmos' | 'juno' | 'stargaze'): string {
    switch (network) {
      case 'cosmos':
        return NetworkConfig.COSMOS.LCD_URL
      case 'juno':
        return NetworkConfig.JUNO.LCD_URL
      case 'stargaze':
        return NetworkConfig.STARGAZE.LCD_URL
      default:
        throw new Error(`Unknown Cosmos network: ${network}`)
    }
  },

  /**
   * Check if a contract address is configured
   */
  isContractConfigured(contractName: string): boolean {
    return !!NetworkConfig.CONTRACTS[contractName as keyof typeof NetworkConfig.CONTRACTS]
  },

  /**
   * Get all configured contract addresses
   */
  getContractAddresses(): Record<string, string> {
    const addresses: Record<string, string> = {}
    for (const [key, value] of Object.entries(NetworkConfig.CONTRACTS)) {
      if (value) {
        addresses[key] = value
      }
    }
    return addresses
  },
}

/**
 * Network Configuration Validation
 * Ensures required environment variables are set before runtime
 */
export function validateNetworkConfig(): {
  valid: boolean
  errors: string[]
  warnings: string[]
} {
  const errors: string[] = []
  const warnings: string[] = []

  // Check required endpoints
  if (!NetworkConfig.SOLANA.RPC_URL) {
    errors.push('SOLANA_RPC_URL is not configured')
    warnings.push('Solana features will not be available')
  }

  if (!NetworkConfig.COSMOS.RPC_URL) {
    errors.push('COSMOS_RPC_URL is not configured')
    warnings.push('Cosmos features will not be available')
  }

  if (!NetworkConfig.COSMOS.LCD_URL) {
    errors.push('COSMOS_LCD_URL is not configured')
    warnings.push('Cosmos REST API will not be available')
  }

  // Optional warnings
  if (!NetworkConfig.SECRET.URL) {
    warnings.push('Secret Network is not configured (PII Vault unavailable)')
  }

  // Check contract addresses
  const requiredContracts = ['COSMOS_RWA', 'COSMOS_ZK_VERIFIER', 'COSMOS_NULLIFIER', 'COSMOS_GOVERNANCE']
  for (const contract of requiredContracts) {
    if (!NetworkConfig.CONTRACTS[contract as keyof typeof NetworkConfig.CONTRACTS]) {
      warnings.push(`${contract} contract address not configured`)
    }
  }

  return {
    valid: errors.length === 0,
    errors,
    warnings,
  }
}
