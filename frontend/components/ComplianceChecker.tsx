'use client'

import { motion, AnimatePresence } from 'framer-motion'
import { useState, useCallback } from 'react'
import { complianceSDK, ComplianceResult } from '@/lib/compliance-sdk'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { cn } from '@/lib/utils'
import { Shield, CheckCircle, XCircle, AlertTriangle, Loader2, Sparkles, Lock, UserCheck, Info } from 'lucide-react'
import { SectionTitle } from '@/components/SectionTitle'

interface ComplianceResultView {
  status: 'clear' | 'pending' | 'flagged' | 'error'
  kycLevel: 'basic' | 'standard' | 'enhanced'
  amlScore: number
  checks: Array<{
    name: string
    status: 'pass' | 'fail' | 'pending' | 'error'
    details?: string
  }>
}

export function ComplianceChecker() {
  const [userAddress, setUserAddress] = useState('')
  const [loading, setLoading] = useState(false)
  const [result, setResult] = useState<ComplianceResultView | null>(null)
  const [error, setError] = useState<string | null>(null)

  const checkCompliance = useCallback(async () => {
    if (!userAddress.trim()) {
      setError('Please enter a wallet address')
      return
    }

    setLoading(true)
    setResult(null)
    setError(null)

    try {
      const complianceResult = await complianceSDK.checkCompliance(userAddress)

      setResult({
        status: complianceResult.status,
        kycLevel: complianceResult.kycLevel,
        amlScore: complianceResult.amlScore,
        checks: complianceResult.checks.map(check => ({
          name: check.type,
          status: check.status,
          details: check.details,
        })),
      })
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Failed to check compliance'
      setError(errorMessage)
      setResult({
        status: 'error',
        kycLevel: 'basic',
        amlScore: 0,
        checks: [{
          name: 'Error',
          status: 'fail',
          details: errorMessage,
        }],
      })
    } finally {
      setLoading(false)
    }
  }, [userAddress])

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'clear':
        return <CheckCircle className="w-10 h-10 sm:w-12 sm:h-12 text-green-500" />
      case 'pending':
        return <Loader2 className="w-10 h-10 sm:w-12 sm:h-12 text-yellow-500 animate-spin" />
      case 'flagged':
        return <AlertTriangle className="w-10 h-10 sm:w-12 sm:h-12 text-red-500" />
      case 'error':
        return <XCircle className="w-10 h-10 sm:w-12 sm:h-12 text-orange-500" />
      default:
        return <Shield className="w-10 h-10 sm:w-12 sm:h-12 text-primary" />
    }
  }

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'clear':
        return 'from-green-500/10 to-green-600/5 border-green-500/30'
      case 'pending':
        return 'from-yellow-500/10 to-yellow-600/5 border-yellow-500/30'
      case 'flagged':
        return 'from-red-500/10 to-red-600/5 border-red-500/30'
      case 'error':
        return 'from-orange-500/10 to-orange-600/5 border-orange-500/30'
      default:
        return 'from-primary/10 to-primary/5 border-primary/30'
    }
  }

  const kycLevelInfo = {
    basic: { label: 'Basic KYC', desc: 'Minimal verification', color: 'text-blue-400' },
    standard: { label: 'Standard KYC', desc: 'Full identity verified', color: 'text-primary' },
    enhanced: { label: 'Enhanced KYC', desc: 'Enhanced due diligence', color: 'text-green-400' },
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
      className="space-y-6"
    >
      <SectionTitle
        title="KYC/AML Compliance Checker"
        description="Verify identity and screening status for wallet addresses"
        icon="✅"
      />

      <Card className="glass-strong border-primary/30 overflow-hidden shadow-depth-2">
        <CardHeader className="bg-gradient-to-r from-primary/10 via-secondary/10 to-accent/10 py-4">
          <CardTitle className="text-xl font-display font-bold text-gradient flex items-center space-x-2">
            <Shield className="w-5 h-5 text-primary" />
            <span>Compliance Checker</span>
          </CardTitle>
        </CardHeader>
        <CardContent className="p-4 sm:p-6">
          <div className="space-y-4 sm:space-y-6">
            {/* Input Section */}
            <div className="space-y-4">
              <div className="space-y-2">
                <label className="text-sm font-medium flex items-center space-x-2">
                  <UserCheck className="w-4 h-4 text-primary" />
                  <span>Wallet Address</span>
                </label>
                <div className="relative">
                  <Input
                    type="text"
                    value={userAddress}
                    onChange={(e) => setUserAddress(e.target.value)}
                    placeholder="0x... or cosmos... or terra..."
                    className="font-mono pr-10"
                    disabled={loading}
                    aria-label="Wallet address to check"
                  />
                  <div className="absolute right-3 top-1/2 -translate-y-1/2">
                    <Shield className="w-5 h-5 text-muted-foreground" />
                  </div>
                </div>
                <p className="text-xs text-muted-foreground flex items-center space-x-1">
                  <Info className="w-3 h-3" />
                  <span>Enter a valid wallet address from any supported chain</span>
                </p>
              </div>

              <motion.div whileHover={{ scale: 1.02 }} whileTap={{ scale: 0.98 }}>
                <Button
                  onClick={checkCompliance}
                  disabled={loading || !userAddress.trim()}
                  variant="glow"
                  className="w-full font-display h-11 text-base"
                >
                  {loading ? (
                    <>
                      <Loader2 className="w-5 h-5 mr-2 animate-spin" />
                      Checking Compliance...
                    </>
                  ) : (
                    <>
                      <Sparkles className="w-5 h-5 mr-2" />
                      Run KYC/AML Check
                    </>
                  )}
                </Button>
              </motion.div>

              {error && (
                <motion.div
                  initial={{ opacity: 0, y: -10 }}
                  animate={{ opacity: 1, y: 0 }}
                  className="p-4 bg-red-500/10 border border-red-500/30 rounded-lg flex items-center space-x-3"
                >
                  <AlertTriangle className="w-5 h-5 text-red-500 flex-shrink-0" />
                  <p className="text-sm text-red-400">{error}</p>
                </motion.div>
              )}
            </div>

            {/* Results Section */}
            <AnimatePresence mode="wait">
              {result && (
                <motion.div
                  key={result.status}
                  initial={{ opacity: 0, scale: 0.9 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.9 }}
                  transition={{ duration: 0.3 }}
                >
                  {/* Status Card */}
                  <div className={cn(
                    "glass-strong rounded-xl border p-4 sm:p-6 mb-4 sm:mb-6",
                    getStatusColor(result.status)
                  )}>
                    <div className="flex items-start space-x-3 sm:space-x-4">
                      <div className="flex-shrink-0">
                        {getStatusIcon(result.status)}
                      </div>
                      <div className="flex-1 space-y-2 sm:space-y-3">
                        <div>
                          <h3 className="text-lg sm:text-xl font-display font-bold mb-1">
                            {result.status === 'clear' && '✓ Fully Compliant'}
                            {result.status === 'pending' && '⏳ Verification Pending'}
                            {result.status === 'flagged' && '✗ Compliance Flagged'}
                            {result.status === 'error' && '⚠ Check Failed'}
                          </h3>
                          <div className="flex flex-wrap items-center gap-2 sm:gap-3 text-xs sm:text-sm">
                            <span className={cn("font-medium", kycLevelInfo[result.kycLevel].color)}>
                              {kycLevelInfo[result.kycLevel].label}
                            </span>
                            <span className="text-muted-foreground">•</span>
                            <span className="text-muted-foreground">{kycLevelInfo[result.kycLevel].desc}</span>
                          </div>
                        </div>

                        {/* AML Score */}
                        <div className="space-y-2">
                          <div className="flex justify-between text-xs sm:text-sm">
                            <span className="text-muted-foreground">AML Risk Score</span>
                            <span className={cn(
                              "font-mono font-bold",
                              result.amlScore >= 80 && "text-green-500",
                              result.amlScore >= 50 && result.amlScore < 80 && "text-yellow-500",
                              result.amlScore < 50 && "text-red-500"
                            )}>
                              {result.amlScore}/100
                            </span>
                          </div>
                          <div className="w-full bg-muted rounded-full h-3 overflow-hidden">
                            <motion.div
                              className={cn(
                                "h-full rounded-full",
                                result.amlScore >= 80 && "bg-gradient-to-r from-green-500 to-green-600",
                                result.amlScore >= 50 && result.amlScore < 80 && "bg-gradient-to-r from-yellow-500 to-yellow-600",
                                result.amlScore < 50 && "bg-gradient-to-r from-red-500 to-red-600"
                              )}
                              initial={{ width: 0 }}
                              animate={{ width: `${result.amlScore}%` }}
                              transition={{ duration: 1, ease: "easeOut" }}
                            />
                          </div>
                          <p className="text-xs text-muted-foreground">
                            {result.amlScore >= 80 && 'Low risk - Minimal AML concerns'}
                            {result.amlScore >= 50 && result.amlScore < 80 && 'Medium risk - Additional review recommended'}
                            {result.amlScore < 50 && 'High risk - Immediate action required'}
                          </p>
                        </div>
                      </div>
                    </div>
                  </div>

                  {/* Detailed Checks */}
                  <div className="space-y-2 sm:space-y-3">
                    <h4 className="font-display font-bold text-base sm:text-lg">Compliance Checks</h4>
                    <div className="space-y-2">
                      {result.checks.map((check, index) => (
                        <motion.div
                          key={index}
                          className={cn(
                            "glass-strong rounded-lg p-3 sm:p-4 border flex items-start space-x-2 sm:space-x-3",
                            check.status === 'pass' && "border-green-500/30 bg-green-500/5",
                            check.status === 'fail' && "border-red-500/30 bg-red-500/5",
                            check.status === 'pending' && "border-yellow-500/30 bg-yellow-500/5",
                            check.status === 'error' && "border-orange-500/30 bg-orange-500/5"
                          )}
                          initial={{ opacity: 0, x: -20 }}
                          animate={{ opacity: 1, x: 0 }}
                          transition={{ delay: index * 0.05 }}
                        >
                          <div className="flex-shrink-0 mt-0.5">
                            {check.status === 'pass' && <CheckCircle className="w-4 h-4 sm:w-5 sm:h-5 text-green-500" />}
                            {check.status === 'fail' && <XCircle className="w-4 h-4 sm:w-5 sm:h-5 text-red-500" />}
                            {check.status === 'pending' && <Loader2 className="w-4 h-4 sm:w-5 sm:h-5 text-yellow-500 animate-spin" />}
                            {check.status === 'error' && <AlertTriangle className="w-4 h-4 sm:w-5 sm:h-5 text-orange-500" />}
                          </div>
                          <div className="flex-1">
                            <p className="font-medium text-sm sm:text-base">{check.name.replace(/_/g, ' ').toUpperCase()}</p>
                            {check.details && (
                              <p className="text-xs sm:text-sm text-muted-foreground mt-0.5 sm:mt-1">{check.details}</p>
                            )}
                          </div>
                        </motion.div>
                      ))}
                    </div>
                  </div>

                  {/* Final Status */}
                  {result.status === 'clear' && (
                    <motion.div
                      initial={{ opacity: 0, y: 10 }}
                      animate={{ opacity: 1, y: 0 }}
                      className="mt-6 p-4 bg-gradient-to-r from-green-500/10 to-emerald-500/10 border border-green-500/30 rounded-lg"
                    >
                      <p className="text-green-400 font-medium flex items-center space-x-2">
                        <CheckCircle className="w-5 h-5" />
                        <span>User is fully compliant and eligible for AEGIS platform participation</span>
                      </p>
                    </motion.div>
                  )}

                  {result.status === 'error' && (
                    <motion.div
                      initial={{ opacity: 0, y: 10 }}
                      animate={{ opacity: 1, y: 0 }}
                      className="mt-6 p-4 bg-gradient-to-r from-orange-500/10 to-amber-500/10 border border-orange-500/30 rounded-lg"
                    >
                      <p className="text-orange-400 font-medium flex items-center space-x-2">
                        <AlertTriangle className="w-5 h-5" />
                        <span>Compliance check failed. Please try again or contact support.</span>
                      </p>
                    </motion.div>
                  )}
                </motion.div>
              )}
            </AnimatePresence>
          </div>
        </CardContent>
      </Card>
    </motion.div>
  )
}
