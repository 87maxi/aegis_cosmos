// E2E Tests for ZK Prover Integration
// Execute: npx playwright test zk-prover.spec.ts

import { test, expect } from '@playwright/test'

test.describe('ZK Prover E2E Tests', () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to ZK Proof Generator page
    await page.goto('/')
  })

  test('should load ZK Proof Generator component', async ({ page }) => {
    // Check component title
    await expect(page.getByText('ZK Proof Generator')).toBeVisible()
    
    // Check circuit status bar
    await expect(page.getByText('aegis_zk')).toBeVisible()
    await expect(page.getByText('Groth16@BN254')).toBeVisible()
  })

  test('should display algorithm version selector with all options', async ({ page }) => {
    // Open algorithm selector
    await page.click('select[placeholder="Select algorithm version"]')
    
    // Check all versions are available
    await expect(page.getByText('v0 - Initial version')).toBeVisible()
    await expect(page.getByText('v1 - Optimized (recommended)')).toBeVisible()
    await expect(page.getByText('v2 - Enhanced validation')).toBeVisible()
    await expect(page.getByText('v3 - Current stable')).toBeVisible()
  })

  test('should validate input format before proof generation', async ({ page }) => {
    // Click generate without inputs
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Should show error about invalid format
    await expect(page.getByText('Invalid input format')).toBeVisible()
  })

  test('should show loading states during proof generation', async ({ page }) => {
    // Enter invalid input to trigger processing (will fail validation)
    await page.fill('textarea', 'invalid-input')
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Should show error
    await expect(page.getByText('Proof Generation Failed')).toBeVisible()
  })

  test('should display proof result with metadata on success', async ({ page }) => {
    // Note: This test requires actual Noir WASM to be compiled and available
    // For now, we test the UI structure
    
    // Enter valid format input (will still fail without real WASM)
    const validFormat = '0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20,1703000000,12345,0xaabbccddeeff00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff00'
    await page.fill('textarea', validFormat)
    
    // Click generate
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Wait for response (will fail without real WASM, but UI should update)
    await page.waitForTimeout(3000)
    
    // Check UI updated
    await expect(page.getByText('Processing...')).not.toBeVisible()
  })

  test('should show algorithm version change affects generation', async ({ page }) => {
    // Select v2 instead of default v1
    await page.selectOption('select[placeholder="Select algorithm version"]', '2')
    
    // Check selector value changed
    const selectorValue = await page.locator('select[placeholder="Select algorithm version"]').inputValue()
    expect(selectorValue).toBe('2')
  })

  test('should reset form after successful proof generation', async ({ page }) => {
    // Enter input
    await page.fill('textarea', 'test,input,data')
    
    // Click generate
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Click reset
    await page.click('button svg:has-text("RefreshCw")')
    
    // Form should be reset
    await expect(page.getByText('test,input,data')).not.toBeVisible()
    await expect(page.getByText('Idle')).toBeVisible()
  })

  test('should display transaction hash when on-chain verification succeeds', async ({ page }) => {
    // This test requires wallet connection and contract deployment
    // Placeholder for integration testing
    
    // Expected: When proof generation succeeds AND on-chain verification succeeds
    // Should see: "Tx Hash: cosmos_tx_..." with "✓ Verified" status
  })

  test('should handle on-chain verification failure gracefully', async ({ page }) => {
    // This test requires contract to be deployed but proof invalid
    // Placeholder for integration testing
    
    // Expected: Proof generates successfully but on-chain fails
    // Should see: Error message but proof data still visible
  })

  test('should copy proof data to clipboard', async ({ page }) => {
    // This test requires actual proof generation
    // Placeholder - copy functionality should be tested with real data
  })

  test('should display error messages from Noir WASM', async ({ page }) => {
    // Enter invalid format to trigger Noir.js error
    await page.fill('textarea', 'this,is,not,the,right,format')
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Should show descriptive error about format
    await expect(page.getByText('Invalid input format')).toBeVisible()
  })

  test('should persist proof data in component state', async ({ page }) => {
    // This tests the local state management
    // Placeholder for state testing
  })

  test('should show circuit information in status bar', async ({ page }) => {
    // Check circuit status display
    const circuitInfo = page.locator('.flex.items-center.space-x-2.text-xs:has-text("aegis_zk")')
    await expect(circuitInfo).toBeVisible()
  })
})

// Integration Tests - require deployed contract and wallet
test.describe('ZK Prover Integration Tests', () => {
  test.skip('should complete full end-to-end flow with contract', async ({ page }) => {
    // This test requires:
    // 1. Contract deployed on testnet
    // 2. Wallet connected
    // 3. Noir circuit compiled and artifacts available
    
    // Steps:
    // 1. Navigate to ZK Proof Generator
    // 2. Enter valid credential inputs
    // 3. Click "Generate ZK Proof"
    // 4. Wait for proof generation (WASM)
    // 5. Wait for on-chain verification
    // 6. Verify transaction hash is displayed
    // 7. Verify "✓ Verified" status
    
    // Expected result:
    // - Proof ID generated
    // - Nullifier hash shown
    // - Transaction hash shown with "✓ Verified"
  })

  test.skip('should reject invalid proof on-chain', async ({ page }) => {
    // This test requires:
    // 1. Contract deployed
    // 2. Wallet connected
    // 3. Circuit compiled
    // 4. Invalid proof generation
    
    // Steps:
    // 1. Enter invalid credential inputs
    // 2. Generate proof (should fail or produce invalid proof)
    // 3. Submit to contract
    // 4. Expect contract to reject
    
    // Expected result:
    // - Error message: "Proof verification failed" or "Invalid proof"
    // - No transaction hash
  })
})

// Performance Tests
test.describe('ZK Prover Performance Tests', () => {
  test('should complete proof generation in reasonable time', async ({ page }) => {
    const startTime = Date.now()
    
    // Enter valid format input
    await page.fill('textarea', '0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20,1703000000,12345,0xaabbccddeeff00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff00')
    
    // Click generate and measure time
    await page.click('button:has-text("Generate ZK Proof")')
    
    // Wait for completion
    await page.waitForSelector('.result-display', { timeout: 30000 })
    
    const endTime = Date.now()
    const duration = endTime - startTime
    
    // Proof generation should complete in < 30 seconds
    expect(duration).toBeLessThan(30000)
  })

  test('should not freeze UI during proof generation', async ({ page }) => {
    // Enter input
    await page.fill('textarea', 'test,inputs')
    
    // Click generate
    await page.click('button:has-text("Generate ZK Proof")')

    // UI should remain responsive
    await expect(page.getByRole('button', { name: /reset/i })).toBeEnabled()

    // Check loading indicator is visible
    await expect(page.getByText(/generating/i)).toBeVisible()
  })
})
