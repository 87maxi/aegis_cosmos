'use client'

import { WalletProvider as HookWalletProvider } from '@/hooks/WalletProvider'

/**
 * WalletProvider Component
 * Wrapper that provides unified multi-chain wallet context at component level
 * This is a convenience wrapper for use in layouts and other parent components
 */
export function WalletProvider({ children }: { children: React.ReactNode }) {
  return <HookWalletProvider>{children}</HookWalletProvider>
}
