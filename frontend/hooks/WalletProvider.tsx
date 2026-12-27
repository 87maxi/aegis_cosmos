'use client'

import { createContext, useContext, useState, useCallback, useEffect, ReactNode } from 'react'
import { ethers } from 'ethers'
import { NetworkConfig } from '@/config/networks'

export enum SupportedChains {
  EVM = 'evm',
  COSMOS = 'cosmos',
  SOLANA = 'solana',
}

export type ChainType = SupportedChains.EVM | SupportedChains.COSMOS | SupportedChains.SOLANA

// Interface para información de wallets disponibles
export interface AvailableWallet {
  id: string
  name: string
  icon: string
  installed: boolean
  chainType: ChainType
  order: number
}

export interface ConnectedWallet {
  address: string | null
  chainId: string | null
  provider: any | null
  isConnected: boolean
  chainType: ChainType | null
}

export interface WalletContextType {
  wallet: ConnectedWallet
  address: string | null
  chainId: string | null
  connectEVM: () => Promise<void>
  connectCosmos: () => Promise<void>
  connectSolana: () => Promise<void>
  /** Conectar a una wallet específica por ID */
  connectByWalletId: (walletId: string) => Promise<void>
  disconnect: () => void
  switchChain: (chainType: ChainType) => Promise<void>
  activeChain: ChainType | null
  detectWallets: () => AvailableWallet[]
}

const WalletContext = createContext<WalletContextType | undefined>(undefined)

export function WalletProvider({ children }: { children: ReactNode }) {
  const [wallet, setWallet] = useState<ConnectedWallet>({
    address: null,
    chainId: null,
    provider: null,
    isConnected: false,
    chainType: null,
  })

  // Start with null activeChain - wallet agnostic until user selects/connects
  const [activeChain, setActiveChain] = useState<ChainType | null>(null)

  const connectEVM = useCallback(async () => {
    if (typeof window.ethereum !== 'undefined') {
      try {
        const ethersProvider = new ethers.BrowserProvider(window.ethereum)
        const accounts = (await window.ethereum.request({ method: 'eth_requestAccounts' })) as string[]
        const network = await ethersProvider.getNetwork()
        setWallet({
          address: accounts[0],
          chainId: String(network.chainId),
          provider: ethersProvider,
          isConnected: true,
          chainType: SupportedChains.EVM,
        })
        setActiveChain(SupportedChains.EVM)
      } catch (error) {
        // Silently handle errors - user can dismiss
        return
      }
    } else {
      // Don't throw error, let UI handle it
      return
    }
  }, [])

  const connectCosmos = useCallback(async () => {
    // Soporte para múltiples wallets Cosmos: Keplr, Leap, Rabit, WalletConnect
    if ('keplr' in window && window.keplr) {
      // Keplr wallet
      try {
        const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
        await window.keplr.enable([chainId])
        const offlineSigner = await window.keplr.getOfflineSigner(chainId)
        const accounts = await offlineSigner.getAccounts()
        setWallet({
          address: accounts[0].address,
          chainId: chainId,
          provider: window.keplr,
          isConnected: true,
          chainType: SupportedChains.COSMOS,
        })
        setActiveChain(SupportedChains.COSMOS)
        console.log('[WalletProvider] Connected to Keplr')
        return
      } catch (error) {
        console.warn('[WalletProvider] Keplr connection failed:', error)
      }
    }

    if ('leap' in window && window.leap) {
      // Leap wallet
      try {
        const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
        await window.leap.enable([chainId])
        const offlineSigner = await window.leap.getOfflineSigner(chainId)
        const accounts = await offlineSigner.getAccounts()
        setWallet({
          address: accounts[0].address,
          chainId: chainId,
          provider: window.leap,
          isConnected: true,
          chainType: SupportedChains.COSMOS,
        })
        setActiveChain(SupportedChains.COSMOS)
        console.log('[WalletProvider] Connected to Leap')
        return
      } catch (error) {
        console.warn('[WalletProvider] Leap connection failed:', error)
      }
    }

    if ('rabit' in window && window.rabit) {
      // Rabit wallet
      try {
        const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
        await window.rabit.enable([chainId])
        const offlineSigner = await window.rabit.getOfflineSigner(chainId)
        const accounts = await offlineSigner.getAccounts()
        setWallet({
          address: accounts[0].address,
          chainId: chainId,
          provider: window.rabit,
          isConnected: true,
          chainType: SupportedChains.COSMOS,
        })
        setActiveChain(SupportedChains.COSMOS)
        console.log('[WalletProvider] Connected to Rabit')
        return
      } catch (error) {
        console.warn('[WalletProvider] Rabit connection failed:', error)
      }
    }

    // Si ninguna wallet está disponible
    console.log('[WalletProvider] No Cosmos wallet detected. Install: Keplr, Leap, or Rabit')
  }, [])

  const connectSolana = useCallback(async () => {
    if ('solana' in window) {
      try {
        const solana = window.solana
        if (!solana) {
          return
        }
        const provider = solana.provider
        const response = await solana.connect()
        const publicKey = response.publicKey.toString()
        setWallet({
          address: publicKey,
          chainId: NetworkConfig.SOLANA.CLUSTER || 'devnet',
          provider: provider,
          isConnected: true,
          chainType: SupportedChains.SOLANA,
        })
        setActiveChain(SupportedChains.SOLANA)
      } catch (error) {
        // Silently handle errors - user can dismiss
        return
      }
    } else {
      // Don't throw error, let UI handle it
      return
    }
  }, [])

  const disconnect = useCallback(() => {
    setWallet({
      address: null,
      chainId: null,
      provider: null,
      isConnected: false,
      chainType: null,
    })
    setActiveChain(SupportedChains.EVM)
  }, [])

  const switchChain = useCallback(async (chainType: ChainType) => {
    disconnect()
    if (chainType === SupportedChains.EVM) await connectEVM()
    else if (chainType === SupportedChains.COSMOS) await connectCosmos()
    else if (chainType === SupportedChains.SOLANA) await connectSolana()
  }, [disconnect, connectEVM, connectCosmos, connectSolana])

  /** Conectar a una wallet específica por ID */
  const connectByWalletId = useCallback(async (walletId: string) => {
    console.log(`[WalletProvider] Connecting to wallet: ${walletId}`)

    if (walletId === 'metamask' || walletId === 'walletconnect') {
      // EVM Wallet
      if (typeof window.ethereum !== 'undefined') {
        try {
          const ethersProvider = new ethers.BrowserProvider(window.ethereum)
          const accounts = (await window.ethereum.request({ method: 'eth_requestAccounts' })) as string[]
          const network = await ethersProvider.getNetwork()
          setWallet({
            address: accounts[0],
            chainId: String(network.chainId),
            provider: ethersProvider,
            isConnected: true,
            chainType: SupportedChains.EVM,
          })
          setActiveChain(SupportedChains.EVM)
          console.log('[WalletProvider] Successfully connected to EVM wallet')
        } catch (error) {
          console.warn('[WalletProvider] EVM connection failed:', error)
        }
      }
      return
    }

    if (walletId === 'keplr') {
      // Keplr wallet
      if ('keplr' in window && window.keplr) {
        try {
          const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
          await window.keplr.enable([chainId])
          const offlineSigner = await window.keplr.getOfflineSigner(chainId)
          const accounts = await offlineSigner.getAccounts()
          setWallet({
            address: accounts[0].address,
            chainId: chainId,
            provider: window.keplr,
            isConnected: true,
            chainType: SupportedChains.COSMOS,
          })
          setActiveChain(SupportedChains.COSMOS)
          console.log('[WalletProvider] Successfully connected to Keplr')
        } catch (error) {
          console.warn('[WalletProvider] Keplr connection failed:', error)
        }
      }
      return
    }

    if (walletId === 'leap') {
      // Leap wallet
      if ('leap' in window && window.leap) {
        try {
          const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
          await window.leap.enable([chainId])
          const offlineSigner = await window.leap.getOfflineSigner(chainId)
          const accounts = await offlineSigner.getAccounts()
          setWallet({
            address: accounts[0].address,
            chainId: chainId,
            provider: window.leap,
            isConnected: true,
            chainType: SupportedChains.COSMOS,
          })
          setActiveChain(SupportedChains.COSMOS)
          console.log('[WalletProvider] Successfully connected to Leap')
        } catch (error) {
          console.warn('[WalletProvider] Leap connection failed:', error)
        }
      }
      return
    }

    if (walletId === 'rabit') {
      // Rabit wallet
      if ('rabit' in window && window.rabit) {
        try {
          const chainId = NetworkConfig.COSMOS.CHAIN_ID || 'aegis-local'
          await window.rabit.enable([chainId])
          const offlineSigner = await window.rabit.getOfflineSigner(chainId)
          const accounts = await offlineSigner.getAccounts()
          setWallet({
            address: accounts[0].address,
            chainId: chainId,
            provider: window.rabit,
            isConnected: true,
            chainType: SupportedChains.COSMOS,
          })
          setActiveChain(SupportedChains.COSMOS)
          console.log('[WalletProvider] Successfully connected to Rabit')
        } catch (error) {
          console.warn('[WalletProvider] Rabit connection failed:', error)
        }
      }
      return
    }

    if (walletId === 'phantom' || walletId === 'solflare') {
      // Solana wallet
      if ('solana' in window && window.solana) {
        try {
          const response = await window.solana.connect()
          const publicKey = response.publicKey.toString()
          setWallet({
            address: publicKey,
            chainId: NetworkConfig.SOLANA.CLUSTER || 'devnet',
            provider: window.solana.provider,
            isConnected: true,
            chainType: SupportedChains.SOLANA,
          })
          setActiveChain(SupportedChains.SOLANA)
          console.log('[WalletProvider] Successfully connected to Solana wallet')
        } catch (error) {
          console.warn('[WalletProvider] Solana connection failed:', error)
        }
      }
      return
    }

    console.warn(`[WalletProvider] Wallet ID not supported: ${walletId}`)
  }, [])

  // Detectar wallets disponibles en el navegador
  const detectWallets = useCallback((): AvailableWallet[] => {
    const wallets: AvailableWallet[] = []

    // Detectar wallets EVM
    if (typeof window.ethereum !== 'undefined') {
      wallets.push({
        id: 'metamask',
        name: 'MetaMask',
        icon: '🦊',
        installed: true,
        chainType: SupportedChains.EVM,
        order: 1,
      })
    }

    // Detectar wallets Cosmos
    if ('keplr' in window) {
      wallets.push({
        id: 'keplr',
        name: 'Keplr',
        icon: '🌌',
        installed: true,
        chainType: SupportedChains.COSMOS,
        order: 1,
      })
    }
    if ('leap' in window) {
      wallets.push({
        id: 'leap',
        name: 'Leap',
        icon: '🦁',
        installed: true,
        chainType: SupportedChains.COSMOS,
        order: 2,
      })
    }
    if ('rabit' in window) {
      wallets.push({
        id: 'rabit',
        name: 'Rabit',
        icon: '🐰',
        installed: true,
        chainType: SupportedChains.COSMOS,
        order: 3,
      })
    }

    // Detectar wallets Solana
    if ('solana' in window && window.solana) {
      const solana = window.solana
      if (solana.isPhantom) {
        wallets.push({
          id: 'phantom',
          name: 'Phantom',
          icon: '🦄',
          installed: true,
          chainType: SupportedChains.SOLANA,
          order: 1,
        })
      } else if (solana.isSolflare) {
        wallets.push({
          id: 'solflare',
          name: 'Solflare',
          icon: '💎',
          installed: true,
          chainType: SupportedChains.SOLANA,
          order: 2,
        })
      } else {
        wallets.push({
          id: 'phantom',
          name: 'Phantom',
          icon: '🦄',
          installed: true,
          chainType: SupportedChains.SOLANA,
          order: 1,
        })
      }
    }

    return wallets.sort((a, b) => a.order - b.order)
  }, [])

  useEffect(() => {
    if (typeof window.ethereum !== 'undefined') {
      const handleChainChanged = (_chainId: unknown) => {
        console.log('EVM chain changed:', _chainId)
        window.location.reload()
      }
      const handleAccountsChanged = (accounts: unknown) => {
        if (Array.isArray(accounts) && accounts.length === 0) disconnect()
        else if (Array.isArray(accounts) && accounts[0]) setWallet(prev => ({ ...prev, address: accounts[0] as string }))
      }
      ;(window.ethereum as any).on('chainChanged', handleChainChanged)
      ;(window.ethereum as any).on('accountsChanged', handleAccountsChanged)
      return () => {
        ;(window.ethereum as any).removeListener('chainChanged', handleChainChanged)
        ;(window.ethereum as any).removeListener('accountsChanged', handleAccountsChanged)
      }
    }
  }, [disconnect])

  const providerValue = {
    wallet,
    address: wallet.address,
    chainId: wallet.chainId,
    connectEVM,
    connectCosmos,
    connectSolana,
    disconnect,
    switchChain,
    activeChain,
    detectWallets,
    connectByWalletId, // Exponer para conexión explícita por wallet
  }

  return (
    <WalletContext.Provider value={providerValue}>
      {children}
    </WalletContext.Provider>
  )
}

export function useWallet() {
  const context = useContext(WalletContext)
  if (!context) {
    throw new Error('useWallet must be used within a WalletProvider')
  }
  return context
}
