// API Route for Asset Transfer
// POST /api/assets/transfer - Transfer an asset

import { NextRequest, NextResponse } from 'next/server'
import { assetRegistrySDK } from '@/lib/asset-registry-sdk'

export async function POST(request: NextRequest) {
  try {
    const body = await request.json()
    
    // Validate required fields
    if (!body.assetId || !body.recipient || typeof body.amount !== 'number') {
      return NextResponse.json(
        {
          success: false,
          error: 'Missing required fields: assetId, recipient, amount',
        },
        { status: 400 }
      )
    }

    // Transfer the asset
    const txHash = await assetRegistrySDK.transferAsset({
      assetId: body.assetId,
      recipient: body.recipient,
      amount: body.amount,
    })

    if (!txHash) {
      return NextResponse.json(
        {
          success: false,
          error: 'Failed to transfer asset',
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
    console.error('Asset transfer API error:', error)
    
    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to transfer asset',
      },
      { status: 500 }
    )
  }
}
