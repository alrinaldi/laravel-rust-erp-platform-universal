import { defineConfig } from '@playwright/test';
export default defineConfig({
    testDir: 'tests/browser',
    use: { channel: process.env.PLAYWRIGHT_CHANNEL, viewport: { width: 1360, height: 930 } },
    timeout: 30000,
});
