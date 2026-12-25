import '@/app/globals.css'
import type { Metadata } from 'next'
import { Orbitron, Space_Grotesk, Fira_Code } from 'next/font/google'
import { WalletProvider } from '@/components/WalletProvider'

// Cyberpunk aesthetic fonts
const orbitron = Orbitron({
  subsets: ['latin'],
  display: 'swap',
  variable: '--font-display',
})

const spaceGrotesk = Space_Grotesk({
  subsets: ['latin'],
  display: 'swap',
  variable: '--font-body',
})

const firaCode = Fira_Code({
  subsets: ['latin'],
  display: 'swap',
  variable: '--font-mono',
})

export const metadata: Metadata = {
  title: 'AEGIS - RWA Tokenization Platform',
  description: 'Cross-chain RWA tokenization platform with ZK proofs and privacy-preserving KYC/AML',
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="en">
      <body className={`${orbitron.variable} ${spaceGrotesk.variable} ${firaCode.variable} font-body antialiased`}>
        <WalletProvider>
          {children}
        </WalletProvider>
      </body>
    </html>
  )
}
