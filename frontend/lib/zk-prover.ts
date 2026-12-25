// ZK Proof Generation SDK - Real Implementation with Noir.js WASM
// This module generates actual ZK proofs using Noir WASM and verifies them on-chain
//
// Integration: AEGIS ZK Credential Verification Circuit
// Circuit Path: public/circuits/aegis-zk/prove_aegis_zk.json
// Algorithm: Groth16 on BN254 curve
//
// API Usage (@noir-lang/noir_js v0.29.0):
// - Noir class with methods: init(), execute(), generateProof(), verifyProof()
// - abiEncode/abiDecode/serializeWitness from @noir-lang/noirc_abi

import { Noir } from '@noir-lang/noir_js'
import { abiEncode, abiDecode, serializeWitness } from '@noir-lang/noirc_abi'
import { CompiledCircuit, InputMap, WitnessMap, ProofData } from '@noir-lang/types'

/**
 * ZKProofResult - Resultado de generación de prueba ZK
 */
export interface ZKProofResult {
  success: boolean
  message: string
  proofId: string
  proofData: string | null
  publicInputs: string[]
  timestamp: number
  circuitType: 'groth16'
  algorithmVersion: number
  nullifierHash: string
  transactionHash?: string
}

/**
 * CredentialInput - Input completo para el circuito AEGIS ZK
 */
export interface CredentialInput {
  // Inputs públicos (se revelan en el proof)
  documentHash: string  // Hex string de 32 bytes
  verificationTimestamp: number
  algorithmVersion: number
  
  // Inputs privados (no se revelan en el proof)
  encryptedPii: number  // Field value
  issuerSignature: string  // Hex string de 64 bytes
}

/**
 * CircuitArtifact - Información del artifact del circuito
 */
interface CircuitArtifact {
  name: string
  version: string
  path: string
  abi: any
  constraints: any
}

// Estado del SDK
let noirInstance: Noir | null = null
let circuitArtifact: CircuitArtifact | null = null
let isInitializing = false
let initPromise: Promise<void> | undefined = undefined

// URL del artifact del circuito (debe estar servido por Next.js)
const CIRCUIT_ARTIFACT_PATH = '/circuits/aegis-zk/prove_aegis_zk.json'

/**
 * Inicializar el circuito Noir WASM
 * Carga el artifact y prepara el circuito para generación de proofs
 */
async function initializeCircuit(): Promise<void> {
  if (noirInstance) {
    return // Ya inicializado
  }

  if (isInitializing) {
    // Esperar si ya hay una inicialización en progreso
    return initPromise
  }

  isInitializing = true

  try {
    // Paso 1: Cargar el artifact del circuito
    console.log('[ZK Prover] Cargando artifact del circuito desde:', CIRCUIT_ARTIFACT_PATH)
    
    const response = await fetch(CIRCUIT_ARTIFACT_PATH)
    if (!response.ok) {
      throw new Error(
        `Failed to fetch circuit artifact: ${response.status} ${response.statusText}\n` +
        `Make sure the circuit artifact is accessible at ${CIRCUIT_ARTIFACT_PATH}\n` +
        `Run: nargo compile && cp target/prove_aegis_zk/*.json public/circuits/aegis-zk/`
      )
    }

    const artifactData = await response.json()
    circuitArtifact = {
      name: artifactData.name || 'aegis_zk',
      version: artifactData.version || '1.0.0',
      path: CIRCUIT_ARTIFACT_PATH,
      abi: artifactData.ABI,
      constraints: artifactData.constraints,
    }

    console.log('[ZK Prover] Circuit artifact loaded:', {
      name: circuitArtifact.name,
      version: circuitArtifact.version,
      constraints: circuitArtifact.constraints?.total,
    })

    // Paso 2: Crear instancia de Noir
    console.log('[ZK Prover] Creating Noir instance...')
    
    noirInstance = new Noir(artifactData as unknown as CompiledCircuit)
    
    // Inicializar el backend WASM
    await noirInstance.init()
    
    console.log('[ZK Prover] Noir instance initialized')
    console.log('[ZK Prover] Circuit ready for proof generation')

  } catch (error) {
    console.error('[ZK Prover] Failed to initialize circuit:', error)
    throw error
  } finally {
    isInitializing = false
    initPromise = undefined
  }
}

/**
 * Convertir hex string a Uint8Array
 */
function hexToUint8Array(hex: string): Uint8Array {
  const cleanHex = hex.startsWith('0x') ? hex.slice(2) : hex
  const bytes = new Uint8Array(cleanHex.length / 2)
  for (let i = 0; i < bytes.length; i++) {
    bytes[i] = parseInt(cleanHex.substr(i * 2, 2), 16)
  }
  return bytes
}

/**
 * Convertir Uint8Array a hex string
 */
function uint8ArrayToHex(bytes: Uint8Array): string {
  return Array.from(bytes)
    .map(b => b.toString(16).padStart(2, '0'))
    .join('')
}

/**
 * Convertir proof a Base64 para envío al contract
 */
function convertProofToBase64(proof: any): string {
  // La estructura del proof de Noir.js puede variar
  // Convertimos a JSON y luego a Base64
  try {
    const proofJson = JSON.stringify(proof)
    const proofBytes = new TextEncoder().encode(proofJson)
    return bufferToBase64(proofBytes)
  } catch (error) {
    console.error('[ZK Prover] Failed to convert proof to Base64:', error)
    throw error
  }
}

/**
 * Generar proof Groth16 usando el circuito Noir
 *
 * @param credential - Credenciales para verificar (públicas + privadas)
 * @returns ZKProofResult con el proof generado
 */
export async function groth16({
  documentHash,
  verificationTimestamp,
  algorithmVersion,
  encryptedPii,
  issuerSignature,
}: CredentialInput): Promise<ZKProofResult> {
  try {
    // Paso 1: Inicializar circuito si no está inicializado
    if (!noirInstance) {
      await initializeCircuit()
    }

    console.log('[ZK Prover] Generating Groth16 proof...')

    // Paso 2: Crear inputs para el circuito
    const inputs: InputMap = {
      credential: {
        document_hash: documentHash,
        verification_timestamp: verificationTimestamp,
        algorithm_version: algorithmVersion,
        encrypted_pii: encryptedPii,
        issuer_signature: issuerSignature,
      },
    }

    // Paso 3: Serializar inputs al formato ABI del circuito
    console.log('[ZK Prover] Serializing inputs...')
    const abi = circuitArtifact?.abi
    if (!abi) {
      throw new Error('Circuit ABI not loaded')
    }

    const witnessMap: WitnessMap = abiEncode(abi, inputs)

    // Paso 4: Generar proof usando Noir
    console.log('[ZK Prover] Generating proof (this may take a moment)...')

    const proofData: ProofData = await noirInstance!.generateProof(inputs)

    console.log('[ZK Prover] Proof generated successfully')

    // Paso 5: Deserializar outputs públicos
    // ProofData tiene: proof (Uint8Array), publicInputs (string[])
    // La estructura del proof depende de cómo se compiló el circuito
    // Usamos abiDecode para extraer los valores públicos si están en el proof
    const proofAsStr = new TextDecoder().decode(proofData.proof)
    let publicOutputs: any = {}

    try {
      // Intentar parsear si el proof contiene metadata serializada
      const proofParsed = JSON.parse(proofAsStr)
      if (proofParsed.vk) {
        publicOutputs = abiDecode(abi, proofParsed.vk)
      } else {
        // Fallback: usar publicInputs directamente
        publicOutputs = {
          nullifier_hash: proofData.publicInputs[0] || '',
          document_hash: proofData.publicInputs[1] || '',
          verification_timestamp: parseInt(proofData.publicInputs[2], 10) || 0,
          algorithm_version: parseInt(proofData.publicInputs[3], 10) || 0,
        }
      }
    } catch (e) {
      // Si no se puede parsear, usar valores por defecto
      publicOutputs = {
        nullifier_hash: proofData.publicInputs[0] || '',
        document_hash: proofData.publicInputs[1] || '',
        verification_timestamp: parseInt(proofData.publicInputs[2], 10) || 0,
        algorithm_version: parseInt(proofData.publicInputs[3], 10) || 0,
      }
    }

    // Paso 6: Convertir proof a Base64 para envío al contract
    const proofBase64 = convertProofToBase64(proofData)

    // Paso 7: Preparar inputs públicos para el contract
    const publicInputsBase64 = [
      publicOutputs.nullifier_hash || '',
      publicOutputs.document_hash || '',
      publicOutputs.verification_timestamp.toString(),
      publicOutputs.algorithm_version.toString(),
    ].map((input: any) => {
      const bytes = typeof input === 'string'
        ? hexToUint8Array(input.startsWith('0x') ? input : '0x' + input)
        : input
      return Buffer.from(bytes).toString('base64')
    })

    // Paso 8: Extraer nullifier hash
    const nullifierHash = publicOutputs.nullifier_hash || ''

    // Paso 9: Generar ID único para el proof
    const proofId = `zk_proof_aegis_${Date.now()}_${Math.random().toString(36).substring(7)}`

    // Paso 10: Preparar proofData para almacenamiento/verificación
    const proofDataJson = JSON.stringify({
      proof: proofBase64,
      public_inputs: publicInputsBase64,
      nullifier_hash: nullifierHash,
      document_hash: publicOutputs.document_hash || '',
      verification_timestamp: publicOutputs.verification_timestamp || 0,
      algorithm_version: publicOutputs.algorithm_version || 0,
      circuit: 'aegis_zk',
      circuit_version: circuitArtifact?.version || '1.0.0',
    })

    console.log('[ZK Prover] Proof details:')
    console.log('  - Proof ID:', proofId)
    console.log('  - Nullifier Hash:', nullifierHash)
    console.log('  - Proof size:', proofDataJson.length, 'bytes')

    return {
      success: true,
      message: 'Groth16 proof generated successfully',
      proofId,
      proofData: proofDataJson,
      publicInputs: publicInputsBase64,
      timestamp: Date.now(),
      circuitType: 'groth16',
      algorithmVersion: publicOutputs.algorithm_version || 0,
      nullifierHash,
    }

  } catch (error) {
    console.error('[ZK Prover] Groth16 proof generation failed:', error)

    // Error handling específico
    if (error instanceof Error) {
      if (error.message.includes('WASM') || error.message.includes('init')) {
        return {
          success: false,
          message: 'WASM initialization failed. Make sure @noir-lang/noir_js is installed and the circuit artifact is available.',
          proofId: '',
          proofData: null,
          publicInputs: [],
          timestamp: Date.now(),
          circuitType: 'groth16',
          algorithmVersion: 0,
          nullifierHash: '',
        }
      }

      if (error.message.includes('artifact')) {
        return {
          success: false,
          message: 'Circuit artifact not found. Run: nargo compile && copy artifacts to public/circuits/aegis-zk/',
          proofId: '',
          proofData: null,
          publicInputs: [],
          timestamp: Date.now(),
          circuitType: 'groth16',
          algorithmVersion: 0,
          nullifierHash: '',
        }
      }

      if (error.message.includes('abiEncode') || error.message.includes('serialize')) {
        return {
          success: false,
          message: 'Credential format error. Check that documentHash is 32 bytes hex, issuerSignature is 64 bytes hex, and algorithmVersion is 0-3.',
          proofId: '',
          proofData: null,
          publicInputs: [],
          timestamp: Date.now(),
          circuitType: 'groth16',
          algorithmVersion: 0,
          nullifierHash: '',
        }
      }
    }

    return {
      success: false,
      message: error instanceof Error ? error.message : 'Failed to generate Groth16 proof',
      proofId: '',
      proofData: null,
      publicInputs: [],
      timestamp: Date.now(),
      circuitType: 'groth16',
      algorithmVersion: 0,
      nullifierHash: '',
    }
  }
}

/**
 * Convertir Uint8Array a Base64 string
 */
function bufferToBase64(buffer: Uint8Array): string {
  return Buffer.from(buffer).toString('base64')
}

/**
 * Convertir Base64 a Uint8Array
 */
function base64ToBuffer(base64: string): Uint8Array {
  return Buffer.from(base64, 'base64')
}

/**
 * Serializar proof para envío a contract CosmWasm
 * @returns Proof data formateado para contract
 */
export function serializeProofForContract(proofResult: ZKProofResult): {
  proof: string
  publicInputs: string[]
  algorithmVersion: string
} {
  if (!proofResult.proofData) {
    throw new Error('No proof data available')
  }

  // Parsear proofData
  const proofData = JSON.parse(proofResult.proofData)

  return {
    proof: proofData.proof, // Ya en Base64
    publicInputs: proofData.public_inputs, // Ya en Base64
    algorithmVersion: proofData.algorithm_version.toString(),
  }
}

/**
 * Verificar proof on-chain usando contract aegis-zk-verifier
 * 
 * @param proofResult - Resultado de generación de proof
 * @param contractAddress - Contract address en Cosmos
 * @returns Transaction hash o null
 */
export async function verifyProofOnChain({
  proofResult,
  contractAddress,
}: {
  proofResult: ZKProofResult
  contractAddress: string
}): Promise<string | null> {
  try {
    console.log('[ZK Prover] Verifying proof on-chain...')
    console.log('  Contract:', contractAddress)

    // Cargar SDK de verificación
    const { zkVerifierSDK } = await import('./zk-verifier-sdk')
    
    // Verificar proof usando el SDK
    const verificationResult = await zkVerifierSDK.verifyProof({
      proof: JSON.parse(proofResult.proofData!).proof,
      publicInputs: JSON.parse(proofResult.proofData!).public_inputs,
      algorithmVersion: proofResult.algorithmVersion.toString(),
    })

    if (!verificationResult.success) {
      throw new Error(verificationResult.message)
    }

    console.log('[ZK Prover] On-chain verification successful')
    console.log('  Transaction:', verificationResult.txHash)

    return verificationResult.txHash || null

  } catch (error) {
    console.error('[ZK Prover] On-chain verification failed:', error)
    throw new Error(
      `On-chain verification failed: ${error instanceof Error ? error.message : 'Unknown error'}`
    )
  }
}

/**
 * Exportar proof para verificación posterior
 */
export function exportProofForVerification(proofResult: ZKProofResult): {
  proofId: string
  proofData: string
  publicInputs: string[]
  timestamp: number
} {
  return {
    proofId: proofResult.proofId,
    proofData: proofResult.proofData || '',
    publicInputs: proofResult.publicInputs,
    timestamp: proofResult.timestamp,
  }
}

/**
 * Cargar proof previamente guardado
 */
export function loadStoredProof(proofId: string): ZKProofResult | null {
  try {
    const stored = localStorage.getItem(`zk_proof_aegis_${proofId}`)
    if (!stored) return null

    return JSON.parse(stored)
  } catch (error) {
    console.error('[ZK Prover] Failed to load stored proof:', error)
    return null
  }
}

/**
 * Guardar proof para verificación futura
 */
export function storeProof(proofResult: ZKProofResult): void {
  try {
    localStorage.setItem(
      `zk_proof_aegis_${proofResult.proofId}`,
      JSON.stringify(proofResult)
    )
    console.log('[ZK Prover] Proof stored for future verification')
  } catch (error) {
    console.error('[ZK Prover] Failed to store proof:', error)
  }
}

/**
 * Listar todos los proofs guardados
 */
export function listStoredProofs(): string[] {
  const proofs: string[] = []
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i)
    if (key && key.startsWith('zk_proof_aegis_')) {
      proofs.push(key.replace('zk_proof_aegis_', ''))
    }
  }
  return proofs
}

/**
 * Limpiar proofs antiguos (más allá de 7 días)
 */
export function cleanupOldProofs(): void {
  const sevenDaysAgo = Date.now() - 7 * 24 * 60 * 60 * 1000
  
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i)
    if (key && key.startsWith('zk_proof_aegis_')) {
      const proof = loadStoredProof(key.replace('zk_proof_aegis_', ''))
      if (proof && proof.timestamp < sevenDaysAgo) {
        localStorage.removeItem(key)
        console.log('[ZK Prover] Cleaned up old proof:', key)
      }
    }
  }
}

// Singleton instance
const ZKProver = {
  groth16,
  verify: verifyProofOnChain,
  export: exportProofForVerification,
  load: loadStoredProof,
  store: storeProof,
  list: listStoredProofs,
  cleanup: cleanupOldProofs,
}

export default ZKProver
