// API Route for Compliance Checks
// POST /api/compliance - Check compliance for a wallet address

import { NextRequest, NextResponse } from 'next/server'
import { complianceSDK } from '@/lib/compliance-sdk'

/**
 * POST /api/compliance
 * Perform KYC/AML compliance check for a wallet address
 */
export async function POST(request: NextRequest) {
  try {
    const body = await request.json()
    
    // Validate request body
    const { walletAddress } = body
    
    if (!walletAddress || typeof walletAddress !== 'string') {
      return NextResponse.json(
        {
          success: false,
          error: 'Wallet address is required',
        },
        { status: 400 }
      )
    }

    // Perform compliance check using SDK
    const result = await complianceSDK.checkCompliance(walletAddress)

    // Return compliance result
    return NextResponse.json({
      success: true,
      data: result,
    })
  } catch (error) {
    console.error('Compliance check API error:', error)
    
    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to perform compliance check',
      },
      { status: 500 }
    )
  }
}

/**
 * GET /api/compliance
 * Get compliance check status for a wallet address (alternative to POST)
 */
export async function GET(request: NextRequest) {
  try {
    const searchParams = request.nextUrl.searchParams
    const walletAddress = searchParams.get('address')
    
    if (!walletAddress) {
      return NextResponse.json(
        {
          success: false,
          error: 'Wallet address query parameter is required',
        },
        { status: 400 }
      )
    }

    const result = await complianceSDK.checkCompliance(walletAddress)

    return NextResponse.json({
      success: true,
      data: result,
    })
  } catch (error) {
    console.error('Compliance check GET API error:', error)
    
    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to perform compliance check',
      },
      { status: 500 }
    )
  }
}

/**
 * API Response types
 */
interface ComplianceResponse {
  success: boolean
  data?: any
  error?: string
}
