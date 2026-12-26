'use client'

import { motion } from 'framer-motion'
import { SupportedChains, useWallet, AvailableWallet } from '@/hooks/WalletProvider'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import { useState, useEffect } from 'react'

/**
 * ChainSelector - Dark Astral Theme
 * Muestra todas las wallets disponibles para cada cadena
 */
export function ChainSelector() {
  const { activeChain, switchChain, wallet, disconnect, detectWallets, connectByWalletId } = useWallet()
  const [availableWallets, setAvailableWallets] = useState<AvailableWallet[]>([])

  // Detectar wallets al montar
  useEffect(() => {
    const wallets = detectWallets()
    setAvailableWallets(wallets)
  }, [detectWallets])

  const chains = [
    {
      id: SupportedChains.EVM,
      name: 'EVM',
      description: 'MetaMask, WalletConnect',
      icon: '⛓️',
      glowColor: 'from-purple-500 to-pink-500',
      disabled: !wallet.isConnected || wallet.chainType !== SupportedChains.EVM,
    },
    {
      id: SupportedChains.COSMOS,
      name: 'Cosmos',
      description: 'Keplr, Leap, Rabit',
      icon: '🌌',
      glowColor: 'from-blue-500 to-cyan-500',
      disabled: !wallet.isConnected || wallet.chainType !== SupportedChains.COSMOS,
    },
    {
      id: SupportedChains.SOLANA,
      name: 'Solana',
      description: 'Phantom, Solflare',
      icon: '🔮',
      glowColor: 'from-emerald-500 to-teal-500',
      disabled: !wallet.isConnected || wallet.chainType !== SupportedChains.SOLANA,
    },
  ]

  const handleChainSwitch = async (chainId: SupportedChains) => {
    if (activeChain === chainId) return
    try {
      await switchChain(chainId)
    } catch (error) {
      console.error('Failed to switch chain:', error)
    }
  }

  const handleDisconnect = () => {
    try {
      disconnect()
    } catch (error) {
      console.error('Failed to disconnect:', error)
    }
  }

  // Filtrar wallets por chainType
  const filteredWallets = availableWallets.filter(w => w.chainType === activeChain)

  // Conectar a wallet específica
  const handleConnectWallet = async (walletId: string) => {
    console.log(`[ChainSelector] Connecting to wallet: ${walletId}`)
    try {
      await connectByWalletId(walletId)
    } catch (error) {
      console.error('Failed to connect wallet:', error)
    }
  }

  return (
    <motion.div
      className="glass-strong rounded-xl p-4 sm:p-5 border border-primary/30 shadow-depth-2"
      initial={{ opacity: 0, scale: 0.95 }}
      animate={{ opacity: 1, scale: 1 }}
      transition={{ duration: 0.3 }}
    >
      <div className="flex items-center justify-between mb-4 pb-3 border-b border-white/10">
        <h3 className="text-lg font-display font-bold text-white flex items-center space-x-2">
          <motion.span
            animate={{ rotate: [0, 10, -10, 0] }}
            transition={{ duration: 3, repeat: Infinity }}
          >
            🌐
          </motion.span>
          <span>Network Selection</span>
        </h3>
        {wallet.isConnected && (
          <motion.div whileHover={{ scale: 1.03 }} whileTap={{ scale: 0.95 }}>
            <Button
              onClick={handleDisconnect}
              variant="destructive"
              size="sm"
              className="text-xs h-8 px-3"
              aria-label="Disconnect from current network"
            >
              Disconnect
            </Button>
          </motion.div>
        )}
      </div>

      <p className="text-sm text-muted-foreground mb-4">
        Select a blockchain network to connect your wallet. You can switch networks at any time.
      </p>

      <div className="space-y-2.5">
        {chains.map((chain, index) => (
          <motion.button
            key={chain.id}
            onClick={() => handleChainSwitch(chain.id)}
            disabled={chain.disabled}
            className={cn(
              "w-full p-1.5 sm:p-2 sm:p-3 rounded-lg border-2 transition-all duration-300 relative overflow-hidden",
              "group",
              "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-background",
              activeChain === chain.id
                ? "bg-primary/10 border-primary/50 shadow-depth-1"
                : "bg-background/50 border-white/10 hover:border-primary/40 hover:bg-primary/5"
            )}
            style={{ opacity: chain.disabled ? 0.4 : 1 }}
            aria-selected={activeChain === chain.id}
            role="button"
            initial={{ opacity: 0, x: -10 }}
            animate={{ opacity: 1, x: 0 }}
            transition={{ delay: index * 0.1 }}
            whileHover={!chain.disabled ? { scale: 1.02, x: 4 } : {}}
            whileTap={!chain.disabled ? { scale: 0.98 } : {}}
          >
            {/* Animated Glow Background */}
            {activeChain === chain.id && (
              <motion.div
                className="absolute inset-0 bg-gradient-to-r opacity-20"
                animate={{ backgroundPosition: ['0%', '100%'] }}
                transition={{ duration: 3, repeat: Infinity }}
                style={{ backgroundSize: '200% 100%' }}
              />
            )}

            <div className="flex items-center justify-between relative z-10">
              <div className="flex items-center space-x-3">
                <motion.div
                  className={cn(
                    "w-12 h-12 rounded-lg flex items-center justify-center text-2xl font-display font-bold transition-all duration-300",
                    activeChain === chain.id
                      ? "bg-gradient-to-br from-primary via-secondary to-accent text-primary-foreground glow-primary shadow-depth-1"
                      : "bg-background/80 text-muted-foreground group-hover:bg-accent/20 group-hover:text-accent-foreground"
                  )}
                  animate={activeChain === chain.id ? { scale: [1, 1.1, 1] } : {}}
                  transition={{ duration: 0.5, repeat: Infinity }}
                >
                  {chain.icon}
                </motion.div>
                <div className="text-left">
                  <p className={cn(
                    "font-bold text-base transition-colors duration-300",
                    activeChain === chain.id ? "text-primary" : "text-foreground group-hover:text-accent-foreground"
                  )}>
                    {chain.name}
                  </p>
                  <p className={cn(
                    "text-sm font-mono",
                    activeChain === chain.id ? "text-primary/70" : "text-muted-foreground group-hover:text-accent/70"
                  )}>
                    {chain.description}
                  </p>
                </div>
              </div>

              <div className="flex items-center space-x-2">
                {wallet.isConnected && wallet.chainType === chain.id && (
                  <motion.div
                    className="flex items-center space-x-1.5"
                    initial={{ opacity: 0, scale: 0 }}
                    animate={{ opacity: 1, scale: 1 }}
                  >
                    <motion.div
                      className="w-2.5 h-2.5 rounded-full bg-green-500"
                      animate={{ opacity: [0.5, 1, 0.5] }}
                      transition={{ duration: 1.5, repeat: Infinity }}
                    />
                    <span className="text-sm text-green-500 font-medium">Connected</span>
                  </motion.div>
                )}
                {activeChain === chain.id && (
                  <motion.div
                    className="w-10 h-10 rounded-full bg-primary/20 flex items-center justify-center"
                    animate={{ rotate: 360 }}
                    transition={{ duration: 3, repeat: Infinity, ease: "linear" }}
                  >
                    <div className="w-2.5 h-2.5 rounded-full bg-primary" />
                  </motion.div>
                )}
              </div>
            </div>
          </motion.button>
        ))}
      </div>

      {/* Wallet Selection Section */}
      <div className="space-y-2 mt-4">
        {wallet.isConnected ? (
          // Mostrar wallet conectada
          <div className="p-3 bg-green-500/10 border border-green-500/30 rounded-lg">
            <div className="flex items-center space-x-3">
              <span className="text-2xl">{filteredWallets[0]?.icon || '✅'}</span>
              <div className="flex-1">
                <p className="text-sm font-semibold text-green-500">Wallet Connected</p>
                <p className="text-xs text-muted-foreground font-mono">
                  {filteredWallets[0]?.name || 'Unknown'}
                </p>
                <p className="text-xs text-muted-foreground font-mono">
                  {wallet.address?.slice(0, 8)}...{wallet.address?.slice(-6) || '----'}
                </p>
              </div>
            </div>
          </div>
        ) : activeChain ? (
          // Mostrar wallets disponibles para la chain seleccionada
          <div>
            <h4 className="text-sm font-semibold mb-2 text-muted-foreground">Available Wallets</h4>
            <div className="space-y-1.5">
              {filteredWallets.map((walletOption, index) => (
                <motion.button
                  key={walletOption.id}
                  onClick={() => handleConnectWallet(walletOption.id)}
                  className={cn(
                    "w-full p-2.5 rounded-lg border-2 transition-all duration-200 flex items-center space-x-3",
                    "hover:border-primary/50 hover:bg-primary/5",
                    "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-background",
                    walletOption.installed
                      ? "bg-background/30 border-white/10 hover:border-primary/50 cursor-pointer"
                      : "bg-red-500/10 border-red-500/30 cursor-not-allowed opacity-50"
                  )}
                  disabled={!walletOption.installed}
                  initial={{ opacity: 0, x: -10 }}
                  animate={{ opacity: 1, x: 0 }}
                  transition={{ delay: index * 0.05 }}
                  whileHover={!walletOption.installed ? {} : { scale: 1.02 }}
                  whileTap={!walletOption.installed ? {} : { scale: 0.98 }}
                  aria-label={`Connect to ${walletOption.name} wallet`}
                >
                  <span className="text-2xl">{walletOption.icon}</span>
                  <div className="flex-1 text-left">
                    <p className="text-sm font-semibold">{walletOption.name}</p>
                    <p className="text-xs text-muted-foreground">
                      {walletOption.installed ? 'Installed' : 'Not installed'}
                    </p>
                  </div>
                  {walletOption.installed && (
                    <motion.div
                      className="w-2.5 h-2.5 rounded-full bg-green-500"
                      animate={{ scale: [1, 1.2, 1] }}
                      transition={{ duration: 1, repeat: Infinity }}
                    />
                  )}
                </motion.button>
              ))}
            </div>
          </div>
        ) : (
          // Sin chain seleccionada
          <div className="p-3 text-center text-sm text-muted-foreground bg-accent/10 border border-accent/20 rounded-lg">
            Select a network to see available wallets
          </div>
        )}
      </div>
    </motion.div>
  )
}
