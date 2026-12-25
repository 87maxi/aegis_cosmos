'use client'

import { motion, AnimatePresence } from 'framer-motion'
import { useState } from 'react'
import { useWallet } from '@/hooks/WalletProvider'
import { ZKProofGenerator } from '@/components/ZKProofGenerator'
import { AssetRegistry } from '@/components/AssetRegistry'
import { ComplianceChecker } from '@/components/ComplianceChecker'
import { Navigation } from '@/components/Navigation'
import { ChainSelector } from '@/components/ChainSelector'

type TabType = 'dashboard' | 'zk-verify' | 'compliance' | 'assets'

export default function Home() {
  const { wallet, connectEVM, disconnect, activeChain } = useWallet()
  const [activeTab, setActiveTab] = useState<TabType>('dashboard')

  const handleConnect = () => {
    connectEVM()
  }

  const renderContent = () => {
    switch (activeTab) {
      case 'dashboard':
        return (
          <div className="space-y-6">
            {/* Chain Selector - Prominent Placement */}
            <motion.div
              initial={{ opacity: 0, y: -10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: 0.1 }}
            >
              <ChainSelector />
            </motion.div>

            {/* Dashboard Welcome Card */}
            <motion.div
              className="glass rounded-xl p-6 border border-primary/30"
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ delay: 0.15 }}
            >
              <div className="flex items-start space-x-4">
                <div className="p-3 rounded-lg bg-primary/20 glow-primary">
                  <SparklesIcon />
                </div>
                <div className="flex-1">
                  <h2 className="text-2xl font-display font-bold text-white mb-2">
                    Welcome to AEGIS Platform
                  </h2>
                  <p className="text-muted-foreground mb-4">
                    Multi-chain RWA tokenization with privacy-preserving compliance checks.
                    Select a feature from the navigation to get started.
                  </p>
                  <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                    <div className="flex items-center space-x-2 text-sm">
                      <span className="text-purple-400">●</span>
                      <span>ZK Proofs</span>
                    </div>
                    <div className="flex items-center space-x-2 text-sm">
                      <span className="text-secondary">●</span>
                      <span>Compliance</span>
                    </div>
                    <div className="flex items-center space-x-2 text-sm">
                      <span className="text-accent">●</span>
                      <span>Asset Registry</span>
                    </div>
                  </div>
                </div>
              </div>
            </motion.div>

            {/* Main Content Grid */}
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 sm:gap-6">
              <motion.div
                className="lg:col-span-2"
                initial={{ opacity: 0, x: -20 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ delay: 0.2 }}
              >
                <AssetRegistry />
              </motion.div>
              <motion.div
                initial={{ opacity: 0, x: 20 }}
                animate={{ opacity: 1, x: 0 }}
                transition={{ delay: 0.3 }}
              >
                <ZKProofGenerator />
              </motion.div>
            </div>
          </div>
        )
      case 'zk-verify':
        return (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
          >
            <ZKProofGenerator />
          </motion.div>
        )
      case 'compliance':
        return (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
            className="max-w-4xl mx-auto"
          >
            <ComplianceChecker />
          </motion.div>
        )
      case 'assets':
        return (
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.5 }}
            className="max-w-6xl mx-auto"
          >
            <AssetRegistry />
          </motion.div>
        )
      default:
        return null
    }
  }

  if (!wallet.isConnected) {
    return (
      <div className="min-h-screen mesh-gradient flex items-center justify-center p-4 relative overflow-hidden">
        {/* Animated Background Elements */}
        <motion.div
          className="absolute top-1/4 left-1/4 w-96 h-96 bg-primary/20 rounded-full blur-3xl"
          animate={{
            scale: [1, 1.2, 1],
            opacity: [0.2, 0.4, 0.2]
          }}
          transition={{ duration: 8, repeat: Infinity }}
        />
        <motion.div
          className="absolute bottom-1/4 right-1/4 w-96 h-96 bg-secondary/10 rounded-full blur-3xl"
          animate={{
            scale: [1, 1.1, 1],
            opacity: [0.1, 0.15, 0.1]
          }}
          transition={{ duration: 10, repeat: Infinity, delay: 2 }}
        />

        <motion.div
          className="text-center max-w-4xl z-10"
          initial={{ opacity: 0, y: 40 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.7 }}
        >
          {/* Logo - Static */}
          <div className="mb-8">
            <h1 className="text-5xl md:text-7xl font-display font-bold text-white mb-4">
              AEGIS
            </h1>
            <p className="text-lg md:text-xl text-muted-foreground font-mono">
              Advanced Encrypted Governance & Institutional Settlement
            </p>
          </div>

          {/* Platform Description */}
          <motion.div
            className="mb-12"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.4 }}
          >
            <h2 className="text-xl md:text-2xl text-primary font-display mb-2">
              Multi-Chain RWA Tokenization Platform
            </h2>
            <p className="text-lg text-muted-foreground mb-4">
              Privacy-Preserving KYC/AML with Zero-Knowledge Proofs
            </p>
            <div className="flex flex-wrap justify-center gap-3 text-sm">
              <span className="px-3 py-1 rounded-full bg-primary/20 border border-primary/30 text-primary">
                Cosmos SDK
              </span>
              <span className="px-3 py-1 rounded-full bg-secondary/20 border border-secondary/30 text-secondary">
                Solana
              </span>
              <span className="px-3 py-1 rounded-full bg-accent/20 border border-accent/30 text-accent">
                EVM Compatible
              </span>
            </div>
          </motion.div>

          {/* CTA Button */}
          <motion.div
            initial={{ opacity: 0, scale: 0.9 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ delay: 0.7 }}
          >
            <motion.button
              onClick={handleConnect}
              className="px-12 py-5 bg-gradient-to-r from-primary via-secondary to-accent text-white font-display text-xl rounded-xl shadow-[0_0_40px_rgba(139,92,246,0.5)] hover:shadow-[0_0_60px_rgba(139,92,246,0.7)] transition-all duration-300 relative overflow-hidden group"
              whileHover={{ scale: 1.05 }}
              whileTap={{ scale: 0.95 }}
            >
              <span className="relative z-10 flex items-center space-x-3">
                <SparklesIcon />
                <span>Connect Wallet to Start</span>
              </span>
              <motion.div
                className="absolute inset-0 bg-white/20"
                animate={{ x: ['-100%', '100%'] }}
                transition={{ duration: 2, repeat: Infinity }}
              />
            </motion.button>
          </motion.div>

          {/* Features */}
          <motion.div
            className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 sm:gap-6 mt-16 sm:mt-20"
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.9 }}
          >
            {[
              { icon: '🔐', title: 'Zero-Knowledge Proofs', desc: 'Privacy-preserving verification', color: 'purple' },
              { icon: '🌍', title: 'Multi-Chain', desc: 'Cosmos, Solana, EVM support', color: 'blue' },
              { icon: '✅', title: 'Compliance First', desc: 'KYC/AML integrated', color: 'green' },
              { icon: '💎', title: 'RWA Tokenization', desc: 'Real-world assets on blockchain', color: 'pink' },
            ].map((feature, index) => (
              <motion.div
                key={index}
                className="glass p-4 sm:p-6 rounded-xl border border-primary/20 hover:border-primary/40 transition-colors"
                whileHover={{ scale: 1.03, y: -3 }}
                transition={{ type: 'spring', stiffness: 300 }}
              >
                <div className="text-3xl sm:text-4xl mb-3">{feature.icon}</div>
                <h3 className="font-display font-bold text-base sm:text-lg mb-1">{feature.title}</h3>
                <p className="text-xs sm:text-sm text-muted-foreground">{feature.desc}</p>
              </motion.div>
            ))}
          </motion.div>
        </motion.div>
      </div>
    )
  }

  return (
    <div className="min-h-screen mesh-gradient">
      <Navigation
        address={wallet.address}
        chainId={wallet.chainId}
        onConnect={handleConnect}
        onDisconnect={disconnect}
        activeTab={activeTab}
        onTabChange={setActiveTab}
      />

      <main className="container mx-auto px-3 sm:px-4 pt-20 sm:pt-24 pb-8 sm:pb-12">
        <motion.div
          key={activeTab}
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -20 }}
          transition={{ duration: 0.3 }}
        >
          {renderContent()}
        </motion.div>
      </main>
    </div>
  )
}

// Simple SVG icon for Sparkles
function SparklesIcon() {
  return (
    <svg
      className="w-6 h-6"
      fill="none"
      viewBox="0 0 24 24"
      stroke="currentColor"
    >
      <path
        strokeLinecap="round"
        strokeLinejoin="round"
        strokeWidth={2}
        d="M5 3v4M3 5h4M6 17v4m-2-2h4m5-16l2.286 6.857L21 12l-5.714 2.143L13 21l-2.286-6.857L5 12l5.714-2.143L13 3z"
      />
    </svg>
  )
}
