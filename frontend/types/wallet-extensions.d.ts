// Global type declarations for wallet extensions and browser APIs

interface Window {
  // EVM / MetaMask
  ethereum?: {
    isMetaMask?: boolean
    request(args: { method: string; params?: unknown[] }): Promise<unknown>
    on(eventName: string, callback: (...args: unknown[]) => void): void
    removeListener(eventName: string, callback: (...args: unknown[]) => void): void
    removeEventListener?(eventName: string, callback: (...args: unknown[]) => void): void
  }

  // Cosmos / Keplr
  keplr?: {
    enable(chainIds: string[]): Promise<void>
    getOfflineSigner(chainId: string): OfflineSigner
    getOfflineSignerAuto(chainId: string): OfflineSigner
    getOfflineSignerOnlyAmino(chainId: string, preferNoSignerButtonAppear: boolean): OfflineSigner
    getKey(chainId: string): Promise<Key>
    signDirect(chainId: string, signer: string, basicDocs: object): Promise<{ signature: object; signDoc: object }>
    signAmino(chainId: string, signer: string, msgs: object): Promise<{ signature: object; signed: object }>
    confirmSignDirect(chainId: string, signer: string, basicDocs: object): Promise<{ signature: object; signDoc: object }>
    confirmSignAmino(chainId: string, signer: string, msgs: object): Promise<{ signature: object; signed: object }>
    sendTx(chainId: string, mode: number, rawTx: Uint8Array): Promise<Uint8Array>
    suggestChain(chainId: string, chainInfo: ChainInfo): Promise<void>
    experimentalAddChain(chainInfo: ChainInfo): Promise<void>
    deleteBrand?: () => void
    checkRoute?: () => boolean
    requestTxFee?: (chainId: string, txHash: Uint8Array, gasAmount: number) => Promise<{ gasAmount: string; feeDenom: string }>
  }

  // Cosmos / Leap
  leap?: {
    enable(chainIds: string[]): Promise<void>
    getOfflineSigner(chainId: string): OfflineSigner
    getOfflineSignerAuto(chainId: string): OfflineSigner
    getOfflineSignerOnlyAmino(chainId: string, preferNoSignerButtonAppear: boolean): OfflineSigner
    getKey(chainId: string): Promise<Key>
    signDirect(chainId: string, signer: string, basicDocs: object): Promise<{ signature: object; signDoc: object }>
    signAmino(chainId: string, signer: string, msgs: object): Promise<{ signature: object; signed: object }>
    confirmSignDirect(chainId: string, signer: string, basicDocs: object): Promise<{ signature: object; signDoc: object }>
    confirmSignAmino(chainId: string, signer: string, msgs: object): Promise<{ signature: object; signed: object }>
    sendTx(chainId: string, mode: number, rawTx: Uint8Array): Promise<Uint8Array>
    suggestChain(chainId: string, chainInfo: ChainInfo): Promise<void>
  }

  // Cosmos / Rabit
  rabit?: {
    enable(chainIds: string[]): Promise<void>
    getOfflineSigner(chainId: string): OfflineSigner
    getOfflineSignerAuto(chainId: string): OfflineSigner
    getKey(chainId: string): Promise<Key>
    signDirect(chainId: string, signer: string, basicDocs: object): Promise<{ signature: object; signDoc: object }>
    sendTx(chainId: string, mode: number, rawTx: Uint8Array): Promise<Uint8Array>
    suggestChain(chainId: string, chainInfo: ChainInfo): Promise<void>
  }

  // Cosmos / WalletConnect
  injective?: {
    enable(chainIds: string[]): Promise<void>
    getOfflineSigner(chainId: string): OfflineSigner
    sendTx(chainId: string, mode: number, rawTx: Uint8Array): Promise<Uint8Array>
  }

  // Solana / Phantom
  solana?: {
    isPhantom?: boolean
    isSolflare?: boolean
    provider?: any
    connect(options?: { onlyIfTrusted?: boolean }): Promise<{ publicKey: PublicKey } & Record<string, unknown>>
    disconnect(): Promise<void>
    on(event: string, listener: (...args: unknown[]) => void): void
    once(event: string, listener: (...args: unknown[]) => void): void
    off(event: string, listener: (...args: unknown[]) => void): void
    publicKey?: PublicKey
    signatureEncoding?: 'base58' | 'base64'
  }
}

interface OfflineSigner {
  getAccounts(): Promise<Array<{ address: string }>>
  signDirect(signerAddress: string, signDoc: SignDoc): Promise<{ signDoc: SignDoc; signature: Signature }>
  signAmino(signerAddress: string, msgs: Array<Msg>): Promise<{ signed: Array<Msg>; signature: Signature }>
}

interface Key {
  algo: 'secp256k1' | 'sr25619'
  chainId: string
  address: string
  bech32Address: string
  publicKey: Uint8Array
  name?: string
  identifier?: string
}

interface SignDoc {
  chain_id: string
  account_number: string
  sequence: string
  fee: { gas_limit: string; amount: Array<{ denom: string; amount: string }> }
  msgs: Array<object>
  memo?: string
}

interface Signature {
  pub_key: { type: string; value: Uint8Array }
  signature: Uint8Array
}

interface Msg {
  type: string
  value: object
}

interface ChainInfo {
  chainId: string
  chainName: string
  rpc: string
  rest: string
  bip44: {
    coinType: number
  }
  coinType?: number
  bech32Config: {
    bech32PrefixAccAddr: string
    bech32PrefixAccPub: string
    bech32PrefixValAddr: string
    bech32PrefixValPub: string
    bech32PrefixConsAddr: string
    bech32PrefixConsPub: string
  }
  currencies: Array<{
    coinDecimals: number
    coinDenom: string
    coinSymbol: string
    coinGeckoId?: string
  }>
  feeCurrency?: {
    coinDecimals: number
    coinDenom: string
    coinSymbol: string
    gasPriceStep: {
      low: number
      average: number
      high: number
    }
  }
  stakeCurrency?: {
    coinDecimals: number
    coinDenom: string
    coinSymbol: string
    coinGeckoId?: string
  }
  slip44?: number
  networkType?: string
}

interface PublicKey {
  toString(): string
  toBytes(): Uint8Array
}
