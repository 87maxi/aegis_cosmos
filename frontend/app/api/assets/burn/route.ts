// API Route for Asset Burn
// POST /api/assets/burn - Burn (redeem) an asset

import { NextRequest, NextResponse } from 'next/server'
import { assetRegistrySDK } from '@/lib/asset-registry-sdk'

export async function POST(request: NextRequest) {
  try {
    const body = await request.json()
    
    // Validate required fields
    if (!body.assetId || typeof body.amount !== 'number') {
      return NextResponse.json(
        {
          success: false,
          error: 'Missing required fields: assetId, amount',
        },
        { status: 400 }
      )
    }

    // Burn the asset
    const txHash = await assetRegistrySDK.burnAsset(body.assetId, body.amount)

    if (!txHash) {
      return NextResponse.json(
        {
          success: false,
          error: 'Failed to burn asset',
        },
        { status: 500 }
      )
    }

    return NextResponse.json({
      success: true,
      data: {
        txHash,
      },
    })
  } catch (error) {
    console.error('Asset burn API error:', error)
    
    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to burn asset',
      },
      { status: 500 }
    )
  }
}
