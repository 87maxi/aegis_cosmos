// E2E Tests for Wallet Flow
// Tests for wallet connection flows

import { test, expect } from '@playwright/test'

test.describe('Wallet Connection Flow', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/')
  })

  test('should display Connect Wallet button when not connected', async ({ page }) => {
    // Check that connect button exists
    const connectButton = page.getByRole('button', { name: /connect wallet/i })
    await expect(connectButton).toBeVisible()
  })

  test('should show chain selector when connected', async ({ page }) => {
    // Mock wallet connection
    await page.evaluate(() => {
      (window as any).ethereum = {
        request: async () => ['0x1234567890abcdef1234567890abcdef12345678'],
        on: () => {},
        removeListener: () => {},
      }
    })

    const connectButton = page.getByRole('button', { name: /connect wallet/i })
    await connectButton.click()

    // After mock connection, check for chain selector
    const chainSelector = page.getByRole('button', { name: /evm/i })
    await expect(chainSelector).toBeVisible()
  })

  test('should disconnect wallet when disconnect button is clicked', async ({ page }) => {
    // Mock wallet connection first
    await page.evaluate(() => {
      (window as any).ethereum = {
        request: async () => ['0x1234567890abcdef1234567890abcdef12345678'],
        on: () => {},
        removeListener: () => {},
      }
    })

    // Connect
    const connectButton = page.getByRole('button', { name: /connect wallet/i })
    await connectButton.click()

    // Check for disconnect button
    const disconnectButton = page.getByRole('button', { name: /disconnect/i })
    await expect(disconnectButton).toBeVisible()

    // Disconnect
    await disconnectButton.click()

    // Should show connect button again
    await expect(connectButton).toBeVisible()
  })
})

test.describe('ZK Proof Generation Flow', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/')
  })

  test('should show ZK Proof Generator component', async ({ page }) => {
    const zkGenerator = page.getByRole('heading', { name: /zk proof generator/i })
    await expect(zkGenerator).toBeVisible()
  })

  test('should show algorithm selection', async ({ page }) => {
    const algorithmSelect = page.getByLabel(/proof algorithm/i)
    await expect(algorithmSelect).toBeVisible()

    // Check that options exist
    const groth16Option = page.getByRole('option', { name: /groth16/i })
    const bn254Option = page.getByRole('option', { name: /bn254/i })
    await expect(groth16Option).toBeVisible()
    await expect(bn254Option).toBeVisible()
  })

  test('should show generate proof button', async ({ page }) => {
    const generateButton = page.getByRole('button', { name: /generate zk proof/i })
    await expect(generateButton).toBeVisible()
  })
})

test.describe('Compliance Check Flow', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/')
  })

  test('should show Compliance Checker component', async ({ page }) => {
    const complianceHeader = page.getByRole('heading', { name: /compliance check/i })
    await expect(complianceHeader).toBeVisible()
  })

  test('should show wallet address input', async ({ page }) => {
    const addressInput = page.getByLabel(/wallet address/i)
    await expect(addressInput).toBeVisible()
  })

  test('should show check compliance button', async ({ page }) => {
    const checkButton = page.getByRole('button', { name: /check compliance/i })
    await expect(checkButton).toBeVisible()
  })

  test('should show loading state when checking compliance', async ({ page }) => {
    const checkButton = page.getByRole('button', { name: /check compliance/i })
    await checkButton.click()

    // Wait for loading state
    await expect(checkButton).toHaveAttribute('disabled', 'true')
  })
})

test.describe('Navigation Tab Flow', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/')
  })

  test('should have dashboard tab', async ({ page }) => {
    const dashboardTab = page.getByRole('button', { name: /dashboard/i })
    await expect(dashboardTab).toBeVisible()
  })

  test('should have ZK Verify tab', async ({ page }) => {
    const zkTab = page.getByRole('button', { name: /zk verify/i })
    await expect(zkTab).toBeVisible()
  })

  test('should have Compliance tab', async ({ page }) => {
    const complianceTab = page.getByRole('button', { name: /compliance/i })
    await expect(complianceTab).toBeVisible()
  })

  test('should have Assets tab', async ({ page }) => {
    const assetsTab = page.getByRole('button', { name: /assets/i })
    await expect(assetsTab).toBeVisible()
  })
})
