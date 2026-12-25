// AEGIS SDK for connecting frontend with smart contracts
// Updated to use consolidated network configuration
import { CosmWasmClient, SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate'
import { DirectSecp256k1HdWallet } from '@cosmjs/proto-signing'
import { NetworkConfig } from '@/config/networks'

export interface ContractConfig {
  contractAddress: string
  chainId: string
  rpcUrl: string
  restUrl: string
}

// Supported networks - using consolidated configuration
export const NETWORKS = {
  JUNO: {
    chainId: NetworkConfig.JUNO.CHAIN_ID,
    rpcUrl: NetworkConfig.JUNO.RPC_URL,
    restUrl: NetworkConfig.JUNO.LCD_URL,
  },
  COSMOS: {
    chainId: NetworkConfig.COSMOS.CHAIN_ID,
    rpcUrl: NetworkConfig.COSMOS.RPC_URL,
    restUrl: NetworkConfig.COSMOS.LCD_URL,
  },
  STARGAZE: {
    chainId: NetworkConfig.STARGAZE.CHAIN_ID,
    rpcUrl: NetworkConfig.STARGAZE.RPC_URL,
    restUrl: NetworkConfig.STARGAZE.LCD_URL,
  },
} as const

export type NetworkName = keyof typeof NETWORKS

export class AegisCosmWasmClient {
  private client: SigningCosmWasmClient | null = null
  private readOnlyClient: CosmWasmClient | null = null
  private wallet: DirectSecp256k1HdWallet | null = null

  // Modo solo lectura inicial para consultas sin wallet
  async initializeReadOnly(network: NetworkName): Promise<void> {
    const config = NETWORKS[network]
    
    try {
      // Crear cliente de solo lectura
      this.readOnlyClient = await CosmWasmClient.connect(config.rpcUrl)
      console.log(`[Aegis SDK] Connected to ${network} read-only: ${config.rpcUrl}`)
    } catch (error) {
      console.warn(`[Aegis SDK] Failed to connect read-only to ${network}:`, error)
    }
  }

  async connect(
    mnemonic: string,
    network: NetworkName
  ): Promise<void> {
    const config = NETWORKS[network]

    // Create wallet from mnemonic
    this.wallet = await DirectSecp256k1HdWallet.fromMnemonic(mnemonic, {
      prefix: network === 'JUNO' ? 'juno' : network === 'COSMOS' ? 'cosmos' : 'stars',
    })

    // Connect to RPC
    this.client = await SigningCosmWasmClient.connectWithSigner(
      config.rpcUrl,
      this.wallet
    )
  }

  async execute(
    contractAddress: string,
    action: object,
    memo: string = '',
    fee: number = 100000
  ): Promise<any> {
    if (!this.client) {
      throw new Error('Not connected. Please connect wallet first.')
    }

    return this.client.execute(
      (await this.wallet?.getAccounts())?.[0].address as string,
      contractAddress,
      action,
      'auto',
      memo
    )
  }

  async query(contractAddress: string, queryMsg: object): Promise<any> {
    // Intentar con cliente de solo lectura primero
    if (this.readOnlyClient) {
      try {
        return await this.readOnlyClient.queryContractSmart(contractAddress, queryMsg)
      } catch (error) {
        console.warn('[Aegis SDK] Read-only query failed:', error)
      }
    }

    // Luego con cliente firmado
    if (this.client) {
      return this.client.queryContractSmart(contractAddress, queryMsg)
    }

    // Si no hay conexión, retornar null en lugar de lanzar error
    // Esto permite que el desarrollo continúe sin wallet o nodo Cosmos
    console.warn('[Aegis SDK] Not connected. No Cosmos node available for queries.')
    return null
  }

  async verifyProof(
    contractAddress: string,
    proof: string,
    inputs: string[],
    algorithmVersion: string
  ): Promise<boolean> {
    const result = await this.query(contractAddress, {
      verify_proof: {
        proof,
        inputs,
        algorithm_version: algorithmVersion,
      },
    })
    return result.success
  }

  async getVerificationKey(
    contractAddress: string,
    algorithmVersion: string
  ): Promise<string | null> {
    const result = await this.query(contractAddress, {
      verification_key: { algorithm_version: algorithmVersion },
    })
    return result
  }

  disconnect(): void {
    this.client = null
    this.wallet = null
  }
}

// Singleton instance
export const aegisClient = new AegisCosmWasmClient()

// Inicializar modo solo lectura para desarrollo sin wallet
// Usar try-catch para evitar errores durante build/SSR
const initReadOnly = async () => {
  try {
    await aegisClient.initializeReadOnly('JUNO')
  } catch (err) {
    // Ignorar errores durante build/SSR ya que no hay nodo disponible
    // Esto permite que el sitio se renderice sin wallet conectada
    if (typeof window !== 'undefined') {
      console.warn('[Aegis SDK] Read-only connection not available:', err)
    }
  }
}

// Inicializar en el lado del cliente
if (typeof window !== 'undefined') {
  initReadOnly()
}
