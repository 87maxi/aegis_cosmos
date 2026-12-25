// API Route for Asset Registry
// GET /api/assets - List all tokenized assets
// POST /api/assets - Mint a new asset

import { NextRequest, NextResponse } from 'next/server'
import { assetRegistrySDK } from '@/lib/asset-registry-sdk'

/**
 * GET /api/assets
 * List all tokenized assets (supports filtering)
 */
export async function GET(request: NextRequest) {
  try {
    const searchParams = request.nextUrl.searchParams

    // Parse query parameters for filtering
    const filters = {
      owner: searchParams.get('owner') || undefined,
      type: searchParams.get('type') as any || undefined,
      status: searchParams.get('status') as any || undefined,
      kycStatus: searchParams.get('kycStatus') as any || undefined,
    }

    // Get assets with filters
    const result = await assetRegistrySDK.getAssets(filters)

    return NextResponse.json({
      success: true,
      data: {
        assets: result.assets,
        total: result.total,
        page: result.page,
        limit: result.limit,
      },
    })
  } catch (error) {
    console.error('Assets list API error:', error)

    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to fetch assets',
      },
      { status: 500 }
    )
  }
}

/**
 * POST /api/assets
 * Mint a new tokenized asset
 */
export async function POST(request: NextRequest) {
  try {
    const body = await request.json()

    // Validate required fields
    const requiredFields = [
      'assetType',
      'name',
      'description',
      'totalSupply',
      'decimals',
      'metadata',
      'recipient',
    ]

    for (const field of requiredFields) {
      if (!(field in body)) {
        return NextResponse.json(
          {
            success: false,
            error: `Missing required field: ${field}`,
          },
          { status: 400 }
        )
      }
    }

    // Mint the asset
    const txHash = await assetRegistrySDK.mintAsset({
      assetType: body.assetType,
      name: body.name,
      description: body.description,
      totalSupply: body.totalSupply,
      decimals: body.decimals,
      metadata: body.metadata,
      recipient: body.recipient,
    })

    if (!txHash) {
      return NextResponse.json(
        {
          success: false,
          error: 'Failed to mint asset',
        },
        { status: 500 }
      )
    }

    return NextResponse.json({
      success: true,
      data: {
        txHash,
        assetId: `asset_${Date.now()}`, // Will be populated after mint
      },
    })
  } catch (error) {
    console.error('Asset mint API error:', error)

    return NextResponse.json(
      {
        success: false,
        error: error instanceof Error ? error.message : 'Failed to mint asset',
      },
      { status: 500 }
    )
  }
}
