'use client'

import { motion } from 'framer-motion'
import { useState, useEffect } from 'react'
import { assetRegistrySDK, Asset as RealAsset } from '@/lib/asset-registry-sdk'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from '@/components/ui/dialog'
import { cn } from '@/lib/utils'
import { Sparkles, TrendingUp, Shield, Lock, Unlock, RefreshCw } from 'lucide-react'
import { SectionTitle } from '@/components/SectionTitle'

// Local state interface compatible with UI
interface Asset {
  id: string
  name: string
  type: 'real_estate' | 'security' | 'commodity' | 'fund'
  chain: 'cosmos' | 'solana' | 'ethereum'
  status: 'active' | 'locked' | 'transferring'
  value: number
  tokenizedAmount: number
  totalSupply: number
}

export function AssetRegistry() {
  // UI-compatible Asset interface (different from SDK's Asset)
  const [assets, setAssets] = useState<any[]>([])
  const [loading, setLoading] = useState(true)
  const [showModal, setShowModal] = useState(false)
  const [filterChain, setFilterChain] = useState<string>('all')
  const [newAssetName, setNewAssetName] = useState('')
  const [newAssetType, setNewAssetType] = useState<string>('real_estate')
  const [totalSupply, setTotalSupply] = useState<string>('')

  // Load assets from Cosmos contract on mount
  useEffect(() => {
    loadAssets()
  }, [])

  const loadAssets = async () => {
    try {
      setLoading(true)
      const result = await assetRegistrySDK.getAssets()

      // Convert to UI-compatible format
      const formattedAssets: Asset[] = result.assets.map(asset => ({
        id: asset.id,
        name: asset.name,
        type: asset.assetType as any,
        chain: 'cosmos',
        status: asset.status === 'minted' ? 'active' : asset.status === 'transferring' ? 'transferring' : 'locked',
        value: 0, // Would come from contract metadata
        tokenizedAmount: asset.totalSupply,
        totalSupply: asset.totalSupply,
      }))

      setAssets(formattedAssets)
    } catch (error) {
      console.error('Failed to load assets:', error)
      // Mostrar mensaje amigable en lugar de crash
      setAssets([])
    } finally {
      setLoading(false)
    }
  }

  const handleRegisterAsset = async () => {
    if (!newAssetName.trim() || !totalSupply) return
    
    try {
      await assetRegistrySDK.mintAsset({
        assetType: newAssetType as any,
        name: newAssetName,
        description: 'New tokenized asset',
        totalSupply: parseInt(totalSupply),
        decimals: 6,
        metadata: {},
        recipient: '',
      })
      
      // Reload assets
      await loadAssets()
      
      // Reset form
      setNewAssetName('')
      setTotalSupply('')
      setShowModal(false)
    } catch (error) {
      console.error('Failed to mint asset:', error)
    }
  }

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'active':
        return <Unlock className="w-4 h-4 text-green-500" />
      case 'locked':
        return <Lock className="w-4 h-4 text-yellow-500" />
      case 'transferring':
        return <TrendingUp className="w-4 h-4 text-blue-500" />
      default:
        return <Shield className="w-4 h-4 text-gray-500" />
    }
  }

  const filteredAssets = filterChain === 'all' || filterChain === 'cosmos'
    ? assets
    : assets.filter(a => a.chain === filterChain)

  const totalValue = assets.reduce((sum, asset) => sum + asset.value, 0)
  const totalTokens = assets.reduce((sum, asset) => sum + asset.tokenizedAmount, 0)

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
      className="space-y-4"
    >
      <SectionTitle
        title="Asset Registry"
        description="View and manage your tokenized real-world assets"
        icon="📊"
      />

      {/* Header Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-3 sm:gap-4">
        <motion.div
          className="glass p-3 sm:p-4 rounded-xl border border-primary/30"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.1 }}
        >
          <div className="flex items-center space-x-2 sm:space-x-3">
            <div className="p-2 sm:p-3 rounded-lg bg-primary/20 glow-primary">
              <Sparkles className="w-5 h-5 sm:w-6 sm:h-6 text-primary" />
            </div>
            <div>
              <p className="text-xs sm:text-sm text-muted-foreground">Total Value</p>
              <p className="text-xl sm:text-2xl font-display font-bold text-gradient">
                ${totalValue.toLocaleString()}
              </p>
            </div>
          </div>
        </motion.div>

        <motion.div
          className="glass p-3 sm:p-4 rounded-xl border border-secondary/30"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.2 }}
        >
          <div className="flex items-center space-x-2 sm:space-x-3">
            <div className="p-2 sm:p-3 rounded-lg bg-secondary/20">
              <Shield className="w-5 h-5 sm:w-6 sm:h-6 text-secondary" />
            </div>
            <div>
              <p className="text-xs sm:text-sm text-muted-foreground">Total Tokens</p>
              <p className="text-xl sm:text-2xl font-display font-bold text-secondary">
                {totalTokens.toLocaleString()}
              </p>
            </div>
          </div>
        </motion.div>

        <motion.div
          className="glass p-3 sm:p-4 rounded-xl border border-accent/30"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.3 }}
        >
          <div className="flex items-center space-x-2 sm:space-x-3">
            <div className="p-2 sm:p-3 rounded-lg bg-accent/20">
              <TrendingUp className="w-5 h-5 sm:w-6 sm:h-6 text-accent" />
            </div>
            <div>
              <p className="text-xs sm:text-sm text-muted-foreground">Assets</p>
              <p className="text-xl sm:text-2xl font-display font-bold text-accent">
                {assets.length}
              </p>
            </div>
          </div>
        </motion.div>
      </div>

      {/* Main Content */}
      <Card className="glass border-primary/30 overflow-hidden">
        <CardHeader className="bg-gradient-to-r from-primary/10 via-secondary/10 to-accent/10 py-3 sm:py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-2">
              {loading && (
                <RefreshCw className="w-4 h-4 text-primary animate-spin" />
              )}
              <CardTitle className="text-lg sm:text-xl font-display font-bold text-gradient flex items-center space-x-1.5 sm:space-x-2">
                <span>💎</span>
                <span>Asset Registry</span>
              </CardTitle>
            </div>
            <Dialog open={showModal} onOpenChange={setShowModal}>
              <DialogTrigger asChild>
                <motion.div whileHover={{ scale: 1.03 }} whileTap={{ scale: 0.95 }}>
                  <Button variant="shimmer" className="text-sm px-3 h-8 font-display">
                    + Register Asset
                  </Button>
                </motion.div>
              </DialogTrigger>
              <DialogContent className="glass border-primary/30 max-w-2xl">
                <DialogHeader>
                  <DialogTitle className="text-lg sm:text-xl font-display font-bold text-gradient">
                    Register New Asset
                  </DialogTitle>
                </DialogHeader>
                <div className="space-y-4 py-4">
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Asset Name</label>
                    <Input placeholder="Enter asset name..." />
                  </div>
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Asset Type</label>
                    <Select>
                      <SelectTrigger>
                        <SelectValue placeholder="Select type" />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="real_estate">Real Estate</SelectItem>
                        <SelectItem value="security">Security</SelectItem>
                        <SelectItem value="commodity">Commodity</SelectItem>
                        <SelectItem value="fund">Fund</SelectItem>
                      </SelectContent>
                    </Select>
                  </div>
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Total Supply</label>
                    <Input type="number" placeholder="0" />
                  </div>
                  <Button variant="glow" className="w-full font-display">
                    Mint Token
                  </Button>
                </div>
              </DialogContent>
            </Dialog>
          </div>
        </CardHeader>
        <CardContent className="p-0">
          {/* Filters */}
          <div className="p-3 border-b border-border flex items-center justify-between">
            <div className="flex items-center space-x-2">
              <Select value={filterChain} onValueChange={setFilterChain}>
                <SelectTrigger className="w-[130px]">
                  <SelectValue placeholder="All Chains" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All Chains</SelectItem>
                  <SelectItem value="cosmos">Cosmos</SelectItem>
                  <SelectItem value="solana">Solana</SelectItem>
                  <SelectItem value="ethereum">Ethereum</SelectItem>
                </SelectContent>
              </Select>
            </div>
            <p className="text-sm text-muted-foreground">
              {filteredAssets.length} assets found
            </p>
          </div>

          {/* Table - Full width, no horizontal scroll */}
          <div className="w-full">
            <table className="w-full">
              <thead className="bg-primary/5">
                <tr className="text-left text-sm text-muted-foreground border-b border-border">
                  <th className="p-3 font-display text-left">Asset Name</th>
                  <th className="p-3 font-display">Type</th>
                  <th className="p-3 font-display">Chain</th>
                  <th className="p-3 font-display">Status</th>
                  <th className="p-3 font-display text-right">Value (USD)</th>
                  <th className="p-3 font-display hidden md:table-cell">Tokens</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border">
                {filteredAssets.map((asset, index) => (
                  <motion.tr
                    key={asset.id}
                    className="hover:bg-accent/10 transition-colors cursor-pointer"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    transition={{ delay: index * 0.05 }}
                    whileHover={{ backgroundColor: 'rgba(139, 92, 246, 0.1)' }}
                  >
                    <td className="p-3">
                      <div className="flex items-center space-x-2">
                        <span className="text-lg">{index === 0 ? '🏢' : index === 1 ? '₿' : '🥇'}</span>
                        <span className="font-medium text-sm sm:text-base">{asset.name}</span>
                      </div>
                    </td>
                    <td className="p-3">
                      <span className={cn(
                        "px-2 py-0.5 rounded-full text-xs font-medium border",
                        asset.type === 'real_estate' && "bg-purple-500/20 text-purple-400 border-purple-500/30",
                        asset.type === 'security' && "bg-blue-500/20 text-blue-400 border-blue-500/30",
                        asset.type === 'commodity' && "bg-amber-500/20 text-amber-400 border-amber-500/30",
                        asset.type === 'fund' && "bg-green-500/20 text-green-400 border-green-500/30"
                      )}>
                        {asset.type.replace('_', ' ')}
                      </span>
                    </td>
                    <td className="p-3">
                      <span className="font-mono text-xs text-primary">
                        {asset.chain.toUpperCase()}
                      </span>
                    </td>
                    <td className="p-3">
                      <div className="flex items-center space-x-1.5">
                        {getStatusIcon(asset.status)}
                        <span className="text-xs text-muted-foreground capitalize">
                          {asset.status}
                        </span>
                      </div>
                    </td>
                    <td className="p-3 text-right font-mono">
                      <span className="text-primary font-bold text-sm sm:text-base">
                        ${asset.value.toLocaleString()}
                      </span>
                    </td>
                    <td className="p-3 hidden md:table-cell">
                      <div className="space-y-1.5">
                        <div className="flex justify-between text-xs">
                          <span className="font-mono">{asset.tokenizedAmount.toLocaleString()}</span>
                          <span className="text-muted-foreground">/ {asset.totalSupply.toLocaleString()}</span>
                        </div>
                        <div className="w-full bg-muted rounded-full h-2 overflow-hidden">
                          <motion.div
                            className={cn(
                              "h-full rounded-full",
                              asset.type === 'real_estate' && "bg-gradient-to-r from-purple-500 to-pink-500",
                              asset.type === 'security' && "bg-gradient-to-r from-blue-500 to-cyan-500",
                              asset.type === 'commodity' && "bg-gradient-to-r from-amber-500 to-yellow-500",
                              asset.type === 'fund' && "bg-gradient-to-r from-green-500 to-emerald-500"
                            )}
                            initial={{ width: 0 }}
                            animate={{ width: `${(asset.tokenizedAmount / asset.totalSupply) * 100}%` }}
                            transition={{ duration: 1, delay: 0.3 + index * 0.1 }}
                          />
                        </div>
                      </div>
                    </td>
                  </motion.tr>
                ))}
              </tbody>
            </table>
          </div>

          {filteredAssets.length === 0 && (
            <div className="text-center py-12">
              <motion.div
                className="text-6xl mb-4"
                animate={{ y: [0, -10, 0] }}
                transition={{ duration: 2, repeat: Infinity }}
              >
                💎
              </motion.div>
              <p className="text-lg font-medium">No assets found</p>
              <p className="text-muted-foreground">Click "Register Asset" to get started</p>
            </div>
          )}
        </CardContent>
      </Card>
    </motion.div>
  )
}
