import { defineConfig, devices } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

function findPreinstalled(prefix: string, relBin: string): string | undefined {
  const base = process.env.PLAYWRIGHT_BROWSERS_PATH || '/opt/ms-playwright';
  if (!fs.existsSync(base)) return undefined;
  const match = fs
    .readdirSync(base)
    .filter((d) => d.startsWith(prefix))
    .sort()
    .pop();
  if (!match) return undefined;
  const candidate = path.join(base, match, relBin);
  return fs.existsSync(candidate) ? candidate : undefined;
}

const chromiumBin = findPreinstalled('chromium-', 'chrome-linux64/chrome')
  ?? findPreinstalled('chromium_headless_shell-', 'chrome-headless-shell-linux64/chrome-headless-shell');
const firefoxBin = findPreinstalled('firefox-', 'firefox/firefox');
const webkitBin = findPreinstalled('webkit-', 'pw_run.sh');

export default defineConfig({
  testDir: './tests',
  timeout: 30_000,
  fullyParallel: false,
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'off',
  },
  webServer: {
    command: 'npx vite preview --host 127.0.0.1 --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: true,
    timeout: 15_000,
  },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        ...(chromiumBin ? { launchOptions: { executablePath: chromiumBin } } : {}),
      },
    },
    {
      name: 'firefox',
      use: {
        ...devices['Desktop Firefox'],
        ...(firefoxBin ? { launchOptions: { executablePath: firefoxBin } } : {}),
      },
    },
    {
      name: 'webkit',
      use: {
        ...devices['Desktop Safari'],
        ...(webkitBin ? { launchOptions: { executablePath: webkitBin } } : {}),
      },
    },
  ],
});
