import { type ClassValue, clsx } from "clsx"
import { twMerge } from "tailwind-merge"

/**
 * Utility function to merge Tailwind CSS classes
 * Combines clsx for conditional classes and twMerge for deduplication
 */
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

/**
 * Format a hash/address for display with truncation
 * @param value - The hash or address to format
 * @param chars - Number of characters to show at start and end (default: 6)
 * @returns Formatted string with ellipsis
 */
export function formatHash(value: string, chars: number = 6): string {
  if (!value) return ''
  if (value.length <= chars * 2 + 3) return value
  return `${value.slice(0, chars)}...${value.slice(-chars)}`
}

/**
 * Format a wallet address for display
 * @param address - The wallet address to format
 * @returns Formatted address with ellipsis
 */
export function formatAddress(address: string): string {
  return formatHash(address, 4)
}

/**
 * Format a DID for display
 * @param did - The DID to format
 * @returns Formatted DID with ellipsis
 */
export function formatDID(did: string): string {
  return formatHash(did, 8)
}

/**
 * Format a timestamp to human-readable format
 * @param timestamp - Unix timestamp in milliseconds
 * @returns Formatted date string
 */
export function formatTimestamp(timestamp: number): string {
  return new Intl.DateTimeFormat('en-US', {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(timestamp))
}

/**
 * Validate a Cosmos address format
 * @param address - The address to validate
 * @returns Boolean indicating validity
 */
export function isValidCosmosAddress(address: string): boolean {
  return /^cosmos1[a-z0-9]{38}$/.test(address)
}

/**
 * Validate an EVM address format
 * @param address - The address to validate
 * @returns Boolean indicating validity
 */
export function isValidEVMAddress(address: string): boolean {
  return /^0x[a-fA-F0-9]{40}$/.test(address)
}

/**
 * Validate a Solana address format (base58)
 * @param address - The address to validate
 * @returns Boolean indicating validity
 */
export function isValidSolanaAddress(address: string): boolean {
  return /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(address)
}

/**
 * Check if an address is valid for any supported chain
 * @param address - The address to validate
 * @returns Object with validity for each chain
 */
export function validateAddress(address: string) {
  return {
    cosmos: isValidCosmosAddress(address),
    evm: isValidEVMAddress(address),
    solana: isValidSolanaAddress(address),
    any: isValidCosmosAddress(address) || isValidEVMAddress(address) || isValidSolanaAddress(address),
  }
}

/**
 * Get the chain type from an address
 * @param address - The address to analyze
 * @returns Chain type or 'unknown'
 */
export function getChainType(address: string): 'cosmos' | 'evm' | 'solana' | 'unknown' {
  if (isValidCosmosAddress(address)) return 'cosmos'
  if (isValidEVMAddress(address)) return 'evm'
  if (isValidSolanaAddress(address)) return 'solana'
  return 'unknown'
}

/**
 * Format a number with locale-aware formatting
 * @param value - The number to format
 * @param options - Intl.NumberFormatOptions
 * @returns Formatted string
 */
export function formatNumber(value: number, options?: Intl.NumberFormatOptions): string {
  return new Intl.NumberFormat('en-US', options).format(value)
}

/**
 * Format a percentage value
 * @param value - The value to format (0-1)
 * @param decimals - Number of decimal places (default: 2)
 * @returns Percentage string
 */
export function formatPercentage(value: number, decimals: number = 2): string {
  return `${(value * 100).toFixed(decimals)}%`
}

/**
 * Clamp a value between min and max
 * @param value - The value to clamp
 * @param min - Minimum value
 * @param max - Maximum value
 * @returns Clamped value
 */
export function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max)
}

/**
 * Debounce a function call
 * @param func - The function to debounce
 * @param wait - Wait time in milliseconds
 * @returns Debounced function
 */
export function debounce<T extends (...args: any[]) => any>(
  func: T,
  wait: number
): (...args: Parameters<T>) => void {
  let timeout: NodeJS.Timeout | null = null
  return (...args: Parameters<T>) => {
    if (timeout) clearTimeout(timeout)
    timeout = setTimeout(() => func(...args), wait)
  }
}
