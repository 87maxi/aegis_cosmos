'use client'

import { motion, AnimatePresence } from 'framer-motion'
import { useState, useEffect } from 'react'
import { assetRegistrySDK, Asset as RealAsset } from '@/lib/asset-registry-sdk'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger } from '@/components/ui/dialog'
import { cn } from '@/lib/utils'
import { Sparkles, TrendingUp, Shield, Lock, Unlock, RefreshCw, Plus, AlertCircle } from 'lucide-react'
import { SectionTitle } from '@/components/SectionTitle'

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
  const [assets, setAssets] = useState<Asset[]>([])
  const [loading, setLoading] = useState(true)
  const [showModal, setShowModal] = useState(false)
  const [filterChain, setFilterChain] = useState<string>('all')
  const [newAssetName, setNewAssetName] = useState('')
  const [newAssetType, setNewAssetType] = useState('real_estate')
  const [totalSupply, setTotalSupply] = useState('')
  const [formError, setFormError] = useState<string | null>(null)

  // Load assets from Cosmos contract on mount
  useEffect(() => {
    loadAssets()
  }, [])

  const loadAssets = async () => {
    try {
      setLoading(true)
      const result = await assetRegistrySDK.getAssets()

      const formattedAssets: Asset[] = result.assets.map(asset => ({
        id: asset.id,
        name: asset.name,
        type: asset.assetType as any,
        chain: 'cosmos',
        status: asset.status === 'minted' ? 'active' : asset.status === 'transferring' ? 'transferring' : 'locked',
        value: 0,
        tokenizedAmount: asset.totalSupply,
        totalSupply: asset.totalSupply,
      }))

      setAssets(formattedAssets)
    } catch (error) {
      console.error('Failed to load assets:', error)
      setAssets([])
    } finally {
      setLoading(false)
    }
  }

  const handleRegisterAsset = async () => {
    setFormError(null)

    if (!newAssetName.trim()) {
      setFormError('Please enter an asset name')
      return
    }

    if (!totalSupply || parseInt(totalSupply) <= 0) {
      setFormError('Please enter a valid total supply')
      return
    }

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

      await loadAssets()
      setNewAssetName('')
      setTotalSupply('')
      setFormError(null)
      setShowModal(false)
    } catch (error) {
      console.error('Failed to mint asset:', error)
      setFormError('Failed to register asset. Please try again.')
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
        icon="💎"
      />

      {/* Header Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-3 sm:gap-4">
        <motion.div
          className="glass-strong p-4 sm:p-5 rounded-xl border border-primary/30 shadow-depth-2 card-hover"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.1 }}
        >
          <div className="flex items-center space-x-3 sm:space-x-4">
            <div className="p-3 sm:p-3.5 rounded-lg bg-primary/20 glow-primary">
              <Sparkles className="w-5 h-5 sm:w-6 sm:h-6 text-primary" />
            </div>
            <div>
              <p className="text-xs sm:text-sm text-muted-foreground">Total Value</p>
              <p className="text-xl sm:text-2xl font-display font-bold bg-gradient-to-r from-primary to-secondary bg-clip-text text-transparent">
                ${totalValue.toLocaleString()}
              </p>
            </div>
          </div>
        </motion.div>

        <motion.div
          className="glass-strong p-4 sm:p-5 rounded-xl border border-secondary/30 shadow-depth-2 card-hover"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.2 }}
        >
          <div className="flex items-center space-x-3 sm:space-x-4">
            <div className="p-3 sm:p-3.5 rounded-lg bg-secondary/20 glow-secondary">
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
          className="glass-strong p-4 sm:p-5 rounded-xl border border-accent/30 shadow-depth-2 card-hover"
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.3 }}
        >
          <div className="flex items-center space-x-3 sm:space-x-4">
            <div className="p-3 sm:p-3.5 rounded-lg bg-accent/20 glow-accent">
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
      <Card className="glass-strong border-primary/30 overflow-hidden shadow-depth-2">
        <CardHeader className="bg-gradient-to-r from-primary/10 via-secondary/10 to-accent/10 py-4">
          <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3">
            <div className="flex items-center space-x-2">
              {loading && (
                <RefreshCw className="w-4 h-4 text-primary animate-spin" />
              )}
              <CardTitle className="text-xl font-display font-bold text-gradient flex items-center space-x-2">
                <span>💎</span>
                <span>Asset Registry</span>
              </CardTitle>
            </div>
            <Dialog open={showModal} onOpenChange={setShowModal}>
              <DialogTrigger asChild>
                <motion.div whileHover={{ scale: 1.03 }} whileTap={{ scale: 0.95 }}>
                  <Button variant="shimmer" className="text-sm px-4 h-9 font-display">
                    <Plus className="w-4 h-4 mr-1.5" />
                    Register Asset
                  </Button>
                </motion.div>
              </DialogTrigger>
              <DialogContent className="glass-strong border-primary/30 max-w-2xl">
                <DialogHeader>
                  <DialogTitle className="text-xl font-display font-bold text-gradient">
                    Register New Asset
                  </DialogTitle>
                </DialogHeader>
                <div className="space-y-4 py-4">
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Asset Name</label>
                    <Input
                      value={newAssetName}
                      onChange={(e) => {
                        setNewAssetName(e.target.value)
                        setFormError(null)
                      }}
                      placeholder="e.g., Manhattan Office Building"
                      aria-invalid={!!formError}
                    />
                  </div>
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Asset Type</label>
                    <Select value={newAssetType} onValueChange={setNewAssetType}>
                      <SelectTrigger>
                        <SelectValue placeholder="Select type" />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="real_estate">🏢 Real Estate</SelectItem>
                        <SelectItem value="security">📈 Security</SelectItem>
                        <SelectItem value="commodity">🥇 Commodity</SelectItem>
                        <SelectItem value="fund">💼 Fund</SelectItem>
                      </SelectContent>
                    </Select>
                  </div>
                  <div className="space-y-2">
                    <label className="text-sm font-medium">Total Supply</label>
                    <Input
                      type="number"
                      value={totalSupply}
                      onChange={(e) => {
                        setTotalSupply(e.target.value)
                        setFormError(null)
                      }}
                      placeholder="e.g., 1000000"
                      min="1"
                      aria-invalid={!!formError}
                    />
                  </div>
                  {formError && (
                    <div className="flex items-center space-x-2 text-red-400 text-sm p-3 bg-red-500/10 border border-red-500/30 rounded-lg">
                      <AlertCircle className="w-4 h-4 flex-shrink-0" />
                      <span>{formError}</span>
                    </div>
                  )}
                  <div className="flex gap-2">
                    <Button
                      variant="outline"
                      className="flex-1"
                      onClick={() => {
                        setShowModal(false)
                        setFormError(null)
                      }}
                    >
                      Cancel
                    </Button>
                    <Button
                      variant="shimmer"
                      className="flex-1"
                      onClick={handleRegisterAsset}
                      disabled={loading}
                    >
                      {loading ? (
                        <>
                          <RefreshCw className="w-4 h-4 mr-2 animate-spin" />
                          Minting...
                        </>
                      ) : (
                        <>
                          <Sparkles className="w-4 h-4 mr-2" />
                          Mint Token
                        </>
                      )}
                    </Button>
                  </div>
                </div>
              </DialogContent>
            </Dialog>
          </div>
        </CardHeader>
        <CardContent className="p-0">
          {/* Filters */}
          <div className="p-3 sm:p-4 border-b border-white/10 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3">
            <div className="flex items-center space-x-2">
              <Select value={filterChain} onValueChange={setFilterChain}>
                <SelectTrigger className="w-[140px]">
                  <SelectValue placeholder="All Chains" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">🌐 All Chains</SelectItem>
                  <SelectItem value="cosmos">🌌 Cosmos</SelectItem>
                  <SelectItem value="solana">🔮 Solana</SelectItem>
                  <SelectItem value="ethereum">⛓️ Ethereum</SelectItem>
                </SelectContent>
              </Select>
              <span className="text-sm text-muted-foreground">
                {filteredAssets.length} {filteredAssets.length === 1 ? 'asset' : 'assets'}
              </span>
            </div>
            <motion.button
              onClick={loadAssets}
              whileHover={{ scale: 1.05 }}
              whileTap={{ scale: 0.95 }}
              className="p-2 rounded-lg hover:bg-white/10 transition-colors"
              aria-label="Refresh asset list"
            >
              <RefreshCw className={cn("w-4 h-4 text-muted-foreground", loading && "animate-spin")} />
            </motion.button>
          </div>

          {/* Table */}
          <div className="w-full overflow-x-auto">
            <table className="w-full">
              <thead className="bg-primary/5">
                <tr className="text-left text-sm text-muted-foreground border-b border-white/10">
                  <th className="p-4 font-display text-left">Asset Name</th>
                  <th className="p-4 font-display">Type</th>
                  <th className="p-4 font-display">Chain</th>
                  <th className="p-4 font-display">Status</th>
                  <th className="p-4 font-display text-right">Value (USD)</th>
                  <th className="p-4 font-display hidden lg:table-cell">Tokens</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/10">
                <AnimatePresence>
                  {filteredAssets.map((asset, index) => (
                    <motion.tr
                      key={asset.id}
                      className="hover:bg-accent/10 transition-colors cursor-pointer"
                      initial={{ opacity: 0 }}
                      animate={{ opacity: 1 }}
                      exit={{ opacity: 0 }}
                      transition={{ delay: index * 0.05 }}
                      whileHover={{ backgroundColor: 'rgba(139, 92, 246, 0.1)' }}
                    >
                      <td className="p-4">
                        <div className="flex items-center space-x-3">
                          <span className="text-xl">{index === 0 ? '🏢' : index === 1 ? '₿' : '🥇'}</span>
                          <span className="font-medium text-sm sm:text-base text-white">{asset.name}</span>
                        </div>
                      </td>
                      <td className="p-4">
                        <span className={cn(
                          "px-3 py-1 rounded-full text-xs font-medium border",
                          asset.type === 'real_estate' && "bg-purple-500/20 text-purple-400 border-purple-500/30",
                          asset.type === 'security' && "bg-blue-500/20 text-blue-400 border-blue-500/30",
                          asset.type === 'commodity' && "bg-amber-500/20 text-amber-400 border-amber-500/30",
                          asset.type === 'fund' && "bg-green-500/20 text-green-400 border-green-500/30"
                        )}>
                          {asset.type.replace('_', ' ')}
                        </span>
                      </td>
                      <td className="p-4">
                        <span className="font-mono text-xs text-primary">
                          {asset.chain.toUpperCase()}
                        </span>
                      </td>
                      <td className="p-4">
                        <div className="flex items-center space-x-2">
                          {getStatusIcon(asset.status)}
                          <span className="text-xs text-muted-foreground capitalize">
                            {asset.status}
                          </span>
                        </div>
                      </td>
                      <td className="p-4 text-right font-mono">
                        <span className="text-primary font-bold text-sm sm:text-base">
                          ${asset.value.toLocaleString()}
                        </span>
                      </td>
                      <td className="p-4 hidden lg:table-cell">
                        <div className="space-y-2">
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
                </AnimatePresence>
              </tbody>
            </table>
          </div>

          {filteredAssets.length === 0 && !loading && (
            <div className="text-center py-12">
              <motion.div
                className="text-6xl mb-4"
                animate={{ y: [0, -10, 0] }}
                transition={{ duration: 2, repeat: Infinity }}
              >
                💎
              </motion.div>
              <p className="text-lg font-medium text-white">No assets found</p>
              <p className="text-muted-foreground">Click "Register Asset" to get started</p>
            </div>
          )}

          {loading && assets.length === 0 && (
            <div className="text-center py-12">
              <RefreshCw className="w-8 h-8 text-primary animate-spin mx-auto mb-4" />
              <p className="text-muted-foreground">Loading assets...</p>
            </div>
          )}
        </CardContent>
      </Card>
    </motion.div>
  )
}
