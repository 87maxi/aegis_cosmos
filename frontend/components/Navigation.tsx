'use client'

import { motion } from 'framer-motion'
import { useWallet } from '@/hooks/WalletProvider'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'

/**
 * Valid tab types for the application
 */
type TabType = 'dashboard' | 'zk-verify' | 'compliance' | 'assets'

/**
 * Navigation Props with type-safe activeTab
 */
interface NavigationProps {
  activeTab: TabType
  onTabChange: (tab: TabType) => void
  address: string | null
  chainId: string | null
  onConnect: () => void
  onDisconnect: () => void
}

/**
 * Navigation Component - Cyberpunk Futurista Design
 */
export function Navigation({ activeTab, onTabChange, address, chainId, onConnect, onDisconnect }: NavigationProps) {
  const tabs: { id: TabType; label: string; icon: string }[] = [
    { id: 'dashboard', label: 'Dashboard', icon: '📊' },
    { id: 'zk-verify', label: 'ZK Verify', icon: '🔐' },
    { id: 'compliance', label: 'Compliance', icon: '✅' },
    { id: 'assets', label: 'Assets', icon: '💎' },
  ]

  return (
    <nav className="fixed top-0 left-0 right-0 z-50 border-b border-primary/20 bg-background/95 backdrop-blur-xl">
      <div className="container mx-auto px-3 sm:px-4">
        <div className="flex items-center justify-between h-14 sm:h-16">
          {/* Logo - Static, no animation */}
          <div className="flex items-center space-x-2">
            <span className="text-2xl font-display font-bold text-white">AEGIS</span>
            <span className="hidden md:block text-xs text-muted-foreground font-mono">
              Advanced Encrypted Governance & Institutional Settlement
            </span>
          </div>

          <div className="flex items-center space-x-2 sm:space-x-3 md:space-x-4 lg:space-x-6">
            {/* Navigation Tabs - Condensed */}
            <div className="flex space-x-0.5 sm:space-x-1">
              {tabs.map((tab, index) => (
                <motion.button
                  key={tab.id}
                  onClick={() => onTabChange(tab.id)}
                  className={cn(
                    "px-2 sm:px-3 py-1.5 rounded-lg transition-all duration-300 flex items-center space-x-1 sm:space-x-1.5",
                    "text-xs sm:text-sm font-medium",
                    activeTab === tab.id
                      ? "bg-primary/20 text-primary border border-primary/30 glow-primary"
                      : "text-muted-foreground hover:bg-accent/20 hover:text-accent-foreground hover:border-accent/30"
                  )}
                  initial={{ opacity: 0, y: -5 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ delay: index * 0.1 }}
                  whileHover={{ scale: 1.03, y: -1 }}
                  whileTap={{ scale: 0.95 }}
                >
                  <motion.span
                    animate={{ rotate: activeTab === tab.id ? [0, 10, -10, 0] : 0 }}
                    transition={{ duration: 0.5 }}
                  >
                    {tab.icon}
                  </motion.span>
                  <span className="hidden sm:inline">{tab.label}</span>
                </motion.button>
              ))}
            </div>

            {/* Wallet Status - Desktop */}
            {address && (
              <motion.div 
                className="hidden md:flex items-center space-x-2 md:space-x-3"
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ delay: 0.5 }}
              >
                <div className="text-xs sm:text-sm">
                  <div className="flex items-center space-x-1.5 sm:space-x-2">
                    <motion.div 
                      className="w-1.5 h-1.5 rounded-full bg-green-500 animate-pulse"
                      animate={{ opacity: [0.5, 1, 0.5] }}
                      transition={{ duration: 2, repeat: Infinity }}
                    />
                    <span className="text-muted-foreground uppercase text-[10px] sm:text-xs font-mono">{chainId || 'unknown'}</span>
                    <span className="text-primary/50">•</span>
                    <span className="font-mono text-primary text-xs sm:text-sm">
                      {address.slice(0, 4)}...{address.slice(-4)}
                    </span>
                  </div>
                </div>

                <motion.div whileHover={{ scale: 1.03 }} whileTap={{ scale: 0.95 }}>
                  <Button
                    onClick={onDisconnect}
                    variant="destructive"
                    size="sm"
                    className="text-xs h-7 px-2 shadow-lg hover:shadow-destructive/25"
                  >
                    Disconnect
                  </Button>
                </motion.div>
              </motion.div>
            )}

            {/* Connect Button - Desktop */}
            {!address && (
              <motion.div
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ delay: 0.6 }}
              >
                <motion.div whileHover={{ scale: 1.03 }} whileTap={{ scale: 0.95 }}>
                  <Button
                    onClick={onConnect}
                    variant="glow"
                    size="sm"
                    className="text-sm h-9 px-4 shadow-lg"
                  >
                    Connect Wallet
                  </Button>
                </motion.div>
              </motion.div>
            )}
          </div>
        </div>
      </div>
    </nav>
  )
}
