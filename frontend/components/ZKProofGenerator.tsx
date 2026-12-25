'use client'

import { motion, AnimatePresence } from 'framer-motion'
import { useState, useCallback } from 'react'
import ZKProver, { ZKProofResult, CredentialInput } from '@/lib/zk-prover'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { Sparkles, Shield, Key, Code, CheckCircle2, XCircle, Loader2, Copy, RefreshCw, Globe } from 'lucide-react'
import { SectionTitle } from '@/components/SectionTitle'

interface ProofResult {
  success: boolean
  message: string
  proofId: string
  timestamp: number
  proofData: string | null
  nullifierHash: string
  algorithmVersion: number
  transactionHash?: string
  onChainStatus?: 'verified' | 'pending' | 'failed'
}

export function ZKProofGenerator() {
  const [loading, setLoading] = useState(false)
  const [proofState, setProofState] = useState<'idle' | 'initializing' | 'compiling' | 'generating' | 'verifying' | 'complete'>('idle')
  const [result, setResult] = useState<ProofResult | null>(null)
  const [algorithmVersion, setAlgorithmVersion] = useState<number>(1)
  const [inputs, setInputs] = useState('')
  const [error, setError] = useState<string | null>(null)

  // Función para convertir inputs del usuario al formato del circuito
  const parseCircuitInputs = (inputString: string): Omit<CredentialInput, 'algorithmVersion'> | null => {
    try {
      const parts = inputString.split(',').map(i => i.trim()).filter(i => i !== '')
      
      if (parts.length < 3) {
        return null
      }

      // Esperamos: documentHash (32 bytes hex), timestamp, pii, issuerSignature (64 bytes hex)
      // Ejemplo: "0x010203...64chars,1703000000,12345,0xaabbcc...128chars"
      
      const documentHash = parts[0]
      const verificationTimestamp = parseInt(parts[1], 10)
      const encryptedPii = parseInt(parts[2], 10)
      const issuerSignature = parts[3] || '0x' + '00'.repeat(64)

      // Validar formato
      if (!documentHash.startsWith('0x') || documentHash.length !== 66) {
        throw new Error('documentHash must be 32 bytes (64 hex chars + 0x prefix)')
      }

      if (isNaN(verificationTimestamp) || verificationTimestamp < 0) {
        throw new Error('Invalid timestamp')
      }

      if (isNaN(encryptedPii) || encryptedPii < 0) {
        throw new Error('Invalid PII value')
      }

      if (!issuerSignature.startsWith('0x') || issuerSignature.length !== 130) {
        throw new Error('issuerSignature must be 64 bytes (128 hex chars + 0x prefix)')
      }

      return {
        documentHash,
        verificationTimestamp,
        encryptedPii,
        issuerSignature,
      }
    } catch (error) {
      console.error('[ZKProofGenerator] Input parsing failed:', error)
      return null
    }
  }

  const generateProof = useCallback(async () => {
    setLoading(true)
    setResult(null)
    setError(null)

    try {
      // Paso 1: Parsear inputs
      const parsedInputs = parseCircuitInputs(inputs)
      
      if (!parsedInputs) {
        throw new Error(
          'Invalid input format.\n\n' +
          'Expected format:\n' +
          'documentHash,timestamp,piiValue,issuerSignature\n\n' +
          'Example:\n' +
          '0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20,1703000000,12345,0xaabbccddeeff00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff00'
        )
      }

      // Paso 2: Inicializar estado
      setProofState('initializing')

      // Paso 3: Generar proof usando SDK real
      console.log('[ZKProofGenerator] Starting proof generation...')
      setProofState('generating')

      const proofResult = await ZKProver.groth16({
        ...parsedInputs,
        algorithmVersion,
      })

      // Paso 4: Verificar resultado
      if (!proofResult.success) {
        throw new Error(proofResult.message)
      }

      // Paso 5: Verificar on-chain
      setProofState('verifying')

      // Obtener contract address desde config
      const contractAddress = process.env.NEXT_PUBLIC_CONTRACT_ADDRESS || 'cosmos1aegiszkverifierexample'

      // Verificación on-chain (en production real)
      // Nota: Esto puede fallar si no hay wallet conectada o contract no deployado
      try {
        const txHash = await ZKProver.verify({
          proofResult,
          contractAddress,
        })

        // Actualizar resultado con txHash
        setResult({
          success: proofResult.success,
          message: proofResult.message,
          proofId: proofResult.proofId,
          timestamp: proofResult.timestamp,
          proofData: proofResult.proofData,
          nullifierHash: proofResult.nullifierHash,
          algorithmVersion: proofResult.algorithmVersion,
          transactionHash: txHash || undefined,
        })
      } catch (onChainError) {
        console.warn('[ZKProofGenerator] On-chain verification failed:', onChainError)
        // No fallemos el proof generation si la on-chain verification falla
        // Mostramos el error pero permitimos continuar
        setResult({
          success: proofResult.success,
          message: proofResult.message + ' (on-chain verification pending)',
          proofId: proofResult.proofId,
          timestamp: proofResult.timestamp,
          proofData: proofResult.proofData,
          nullifierHash: proofResult.nullifierHash,
          algorithmVersion: proofResult.algorithmVersion,
          transactionHash: undefined,
        })
      }

      // Guardar proof para referencia futura
      ZKProver.store(proofResult)

      setProofState('complete')
      console.log('[ZKProofGenerator] Proof generation successful:', proofResult.proofId)

    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Failed to generate proof'
      setError(errorMessage)
      setProofState('idle')
      
      setResult({
        success: false,
        message: errorMessage,
        proofId: '',
        timestamp: Date.now(),
        proofData: null,
        nullifierHash: '',
        algorithmVersion: 0,
      })
    } finally {
      setLoading(false)
    }
  }, [inputs, algorithmVersion])

  const copyToClipboard = async (text: string) => {
    if (text) {
      try {
        await navigator.clipboard.writeText(text)
      } catch (err) {
        console.error('[ZKProofGenerator] Failed to copy to clipboard:', err)
      }
    }
  }

  const resetForm = () => {
    setInputs('')
    setResult(null)
    setError(null)
    setProofState('idle')
  }

  // Determinar estado de loading
  const getLoadingMessage = () => {
    switch (proofState) {
      case 'initializing':
        return 'Loading Noir WASM circuit...'
      case 'compiling':
        return 'Compiling circuit constraints...'
      case 'generating':
        return 'Generating Groth16 proof...'
      case 'verifying':
        return 'Verifying proof on-chain...'
      default:
        return 'Processing...'
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5 }}
      className="space-y-4"
    >
      <SectionTitle
        title="ZK Proof Generator"
        description="Generate zero-knowledge proofs for privacy-preserving credential verification"
        icon="🔐"
      />

      <Card className="glass border-primary/30 overflow-hidden">
        <CardHeader className="bg-gradient-to-r from-primary/10 via-accent/10 to-secondary/10 py-3 sm:py-4">
          <CardTitle className="text-lg sm:text-xl font-display font-bold text-gradient flex items-center space-x-1.5 sm:space-x-2">
            <span>🔐</span>
            <span>ZK Proof Generator</span>
          </CardTitle>
        </CardHeader>
        <CardContent className="p-4">
          <div className="space-y-4">
            {/* Circuit Status */}
            <div className="p-3 bg-background/50 rounded-lg border border-border">
              <div className="flex items-center space-x-2 text-xs">
                <Globe className="w-3.5 h-3.5 text-muted-foreground" />
                <span className="text-muted-foreground">Circuit:</span>
                <code className="text-xs font-mono text-primary">aegis_zk</code>
                <span className="text-muted-foreground">|</span>
                <code className="text-xs font-mono text-secondary">Groth16@BN254</code>
                {proofState !== 'idle' && proofState !== 'complete' && (
                  <>
                    <span className="text-muted-foreground">|</span>
                    <Loader2 className="w-3.5 h-3.5 animate-spin text-primary" />
                    <span className="text-primary">{getLoadingMessage()}</span>
                  </>
                )}
              </div>
            </div>

            {/* Algorithm Version Selector */}
            <div className="space-y-2">
              <label className="text-xs sm:text-sm font-medium flex items-center space-x-2">
                <Code className="w-3.5 h-3.5 sm:w-4 sm:h-4 text-primary" />
                <span>Verification Algorithm Version</span>
              </label>
              <Select value={algorithmVersion.toString()} onValueChange={(v) => setAlgorithmVersion(parseInt(v))}>
                <SelectTrigger className="w-full">
                  <SelectValue placeholder="Select algorithm version" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="0">
                    <div className="flex items-center space-x-2">
                      <Sparkles className="w-3.5 h-3.5 text-purple-400" />
                      <span className="text-xs sm:text-sm">v0 - Initial version</span>
                    </div>
                  </SelectItem>
                  <SelectItem value="1">
                    <div className="flex items-center space-x-2">
                      <Key className="w-3.5 h-3.5 text-cyan-400" />
                      <span className="text-xs sm:text-sm">v1 - Optimized (recommended)</span>
                    </div>
                  </SelectItem>
                  <SelectItem value="2">
                    <div className="flex items-center space-x-2">
                      <Shield className="w-3.5 h-3.5 text-green-400" />
                      <span className="text-xs sm:text-sm">v2 - Enhanced validation</span>
                    </div>
                  </SelectItem>
                  <SelectItem value="3">
                    <div className="flex items-center space-x-2">
                      <CheckCircle2 className="w-3.5 h-3.5 text-accent-400" />
                      <span className="text-xs sm:text-sm">v3 - Current stable</span>
                    </div>
                  </SelectItem>
                </SelectContent>
              </Select>
              <p className="text-xs text-muted-foreground">
                Version determines the validation rules applied to credentials
              </p>
            </div>

            {/* Inputs */}
            <div className="space-y-2">
              <label className="text-xs sm:text-sm font-medium flex items-center space-x-2">
                <Key className="w-3.5 h-3.5 sm:w-4 sm:h-4 text-accent" />
                <span>Credential Inputs</span>
              </label>
              <textarea
                value={inputs}
                onChange={(e) => setInputs(e.target.value)}
                placeholder="documentHash,timestamp,piiValue,issuerSignature
Example:
0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20,1703000000,12345,0xaabbccddeeff00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff00"
                className="w-full bg-background/50 border border-input rounded-lg px-3 py-2.5 text-xs font-mono focus:outline-none focus:ring-2 focus:ring-primary focus:border-transparent resize-none h-32 placeholder:text-muted-foreground"
                disabled={loading || proofState !== 'idle'}
              />
              <p className="text-xs text-muted-foreground">
                <strong>Public inputs (revealed in proof):</strong> documentHash, timestamp{'\n'}
                <strong>Private inputs (hidden):</strong> piiValue, issuerSignature
              </p>
            </div>

            {/* Action Button */}
            <div className="flex space-x-2">
              <motion.div whileHover={{ scale: 1.02 }} whileTap={{ scale: 0.98 }}>
                <Button
                  onClick={generateProof}
                  disabled={loading || proofState !== 'idle' || !inputs.trim()}
                  variant="shimmer"
                  className="flex-1 text-sm font-display h-9"
                >
                  {loading ? (
                    <>
                      <Loader2 className="w-4 h-4 mr-2 animate-spin" />
                      <span className="hidden sm:inline">{getLoadingMessage()}</span>
                      <span className="sm:hidden">{getLoadingMessage()}</span>
                    </>
                  ) : (
                    <>
                      <Shield className="w-4 h-4 mr-2" />
                      <span className="hidden sm:inline">Generate ZK Proof</span>
                      <span className="sm:hidden">ZK Proof</span>
                    </>
                  )}
                </Button>
              </motion.div>

              {result && (
                <motion.button
                  onClick={resetForm}
                  disabled={loading}
                  className="p-2.5 rounded-lg border border-input hover:bg-accent/20 transition-colors"
                >
                  <RefreshCw className="w-4 h-4 text-muted-foreground" />
                </motion.button>
              )}
            </div>

            {/* Error Display */}
            <AnimatePresence>
              {error && (
                <motion.div
                  initial={{ opacity: 0, y: -10 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -10 }}
                  className="p-3 bg-red-500/10 border border-red-500/30 rounded-lg flex items-start space-x-2"
                >
                  <XCircle className="w-4 h-4 text-red-500 flex-shrink-0 mt-0.5" />
                  <div className="flex-1">
                    <p className="text-sm font-medium text-red-400">Proof Generation Failed</p>
                    <p className="text-xs text-red-400/80 mt-1 whitespace-pre-line">{error}</p>
                  </div>
                </motion.div>
              )}
            </AnimatePresence>

            {/* Result Display */}
            <AnimatePresence mode="wait">
              {result && (
                <motion.div
                  key={result.proofId || 'result'}
                  initial={{ opacity: 0, scale: 0.95 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.95 }}
                  className={cn(
                    "glass rounded-xl border p-4",
                    result.success ? "border-green-500/30 bg-green-500/5" : "border-red-500/30 bg-red-500/5"
                  )}
                >
                  <div className="flex items-start space-x-3">
                    <div className="flex-shrink-0">
                      {result.success ? (
                        <div className="w-12 h-12 rounded-full bg-green-500/20 flex items-center justify-center">
                          <CheckCircle2 className="w-6 h-6 text-green-500" />
                        </div>
                      ) : (
                        <div className="w-12 h-12 rounded-full bg-red-500/20 flex items-center justify-center">
                          <XCircle className="w-6 h-6 text-red-500" />
                        </div>
                      )}
                    </div>
                    <div className="flex-1 space-y-2">
                      <div>
                        <h4 className={cn(
                          "font-display font-bold text-base",
                          result.success ? "text-green-500" : "text-red-500"
                        )}>
                          {result.message}
                        </h4>
                      </div>

                      {result.proofId && (
                        <div className="space-y-1.5">
                          <div className="grid grid-cols-2 gap-2 text-xs">
                            <div className="flex items-center justify-between">
                              <span className="text-muted-foreground">Proof ID</span>
                              <code className="text-xs bg-background/50 px-1.5 py-0.5 rounded border border-input font-mono truncate max-w-[200px]">
                                {result.proofId}
                              </code>
                            </div>
                            <div className="flex items-center justify-between">
                              <span className="text-muted-foreground">Algorithm</span>
                              <span className="font-mono text-xs">Groth16@BN254</span>
                            </div>
                            <div className="flex items-center justify-between">
                              <span className="text-muted-foreground">Version</span>
                              <span className="font-mono text-xs">v{result.algorithmVersion}</span>
                            </div>
                            <div className="flex items-center justify-between">
                              <span className="text-muted-foreground">Generated</span>
                              <span className="font-mono text-xs">
                                {new Date(result.timestamp).toLocaleTimeString()}
                              </span>
                            </div>
                          </div>

                          <div className="pt-2 border-t border-border">
                            <div className="flex items-center justify-between text-xs">
                              <span className="text-muted-foreground">Nullifier Hash</span>
                              <code className="text-xs bg-background/50 px-1.5 py-0.5 rounded border border-input font-mono truncate max-w-[200px]">
                                {result.nullifierHash || 'N/A'}
                              </code>
                            </div>
                            {result.transactionHash && (
                              <div className="flex items-center justify-between text-xs mt-2">
                                <span className="text-muted-foreground">Tx Hash</span>
                                <div className="flex items-center space-x-1">
                                  <code className="text-xs bg-green-500/20 px-1.5 py-0.5 rounded border border-green-500/30 font-mono truncate max-w-[150px] text-green-400">
                                    {result.transactionHash.substring(0, 20)}...
                                  </code>
                                  <span className="text-green-400 text-xs">✓ Verified</span>
                                </div>
                              </div>
                            )}
                            {result.onChainStatus === 'failed' && (
                              <div className="flex items-center justify-between text-xs mt-2">
                                <span className="text-muted-foreground">On-Chain Status</span>
                                <span className="text-red-400 text-xs">⚠ Verification failed</span>
                              </div>
                            )}
                          </div>
                        </div>
                      )}

                      {result.proofData && (
                        <div className="pt-2 border-t border-border">
                          <div className="flex items-center justify-between mb-2">
                            <span className="text-xs text-muted-foreground">Proof Data (Base64)</span>
                            <motion.button
                              onClick={() => copyToClipboard(result.proofData || '')}
                              whileHover={{ scale: 1.05 }}
                              whileTap={{ scale: 0.95 }}
                              className="p-1.5 rounded-lg hover:bg-accent/20 transition-colors"
                              title="Copy to clipboard"
                            >
                              <Copy className="w-3.5 h-3.5 text-muted-foreground" />
                            </motion.button>
                          </div>
                          <code className="text-xs bg-background/50 px-2 py-1.5 rounded border border-input font-mono max-h-20 overflow-y-auto block">
                            {result.proofData.substring(0, 100)}...
                            <span className="text-muted-foreground">
                              [{result.proofData.length} bytes total]
                            </span>
                          </code>
                        </div>
                      )}
                    </div>
                  </div>
                </motion.div>
              )}
            </AnimatePresence>

            {/* Empty State */}
            {!result && !error && (
              <div className="text-center py-6">
                <div className="inline-flex items-center justify-center w-12 h-12 rounded-full bg-primary/10 mb-3">
                  {loading ? (
                    <Loader2 className="w-6 h-6 text-primary animate-spin" />
                  ) : (
                    <Sparkles className="w-6 h-6 text-primary animate-pulse" />
                  )}
                </div>
                <p className="text-muted-foreground text-xs px-4">
                  {loading
                    ? 'Generating zero-knowledge proof...'
                    : 'Enter credential inputs above and click "Generate ZK Proof" to create a privacy-preserving proof of credential validity'}
                </p>
              </div>
            )}
          </div>
        </CardContent>
      </Card>
    </motion.div>
  )
}
