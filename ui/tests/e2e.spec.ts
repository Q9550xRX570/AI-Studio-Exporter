import { expect, test } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

const ARTIFACT_DIR =
  process.env.SCREENSHOT_DIR ||
  path.resolve(import.meta.dirname, '..', 'test-results', 'screenshots');

fs.mkdirSync(ARTIFACT_DIR, { recursive: true });

test.describe('AI Studio Exporter — Cross-Engine UI & Functional Verification', () => {
  test('AI Studio dark/light, minimal backup, 400-turn virtual scroll, and Antigravity mode', async ({
    page,
  }, testInfo) => {
    const engine = testInfo.project.name;
    page.on('pageerror', (err) => console.error(`[${engine} pageerror]`, err));

    // 1. AI Studio Dark Mode @ 1920x932 (exact reference aspect ratio)
    await page.setViewportSize({ width: 1920, height: 932 });
    await page.goto('/#/ai_studio/c/conv-neutral-1', { waitUntil: 'networkidle' });
    await expect(page.locator('.ais-conv-heading')).toHaveText('Memory Layout & Pagination Benchmark', {
      timeout: 10_000,
    });
    await expect(page.locator('.ais-right-panel')).toBeVisible();
    await expect(page.locator('.turn-rail')).toBeVisible();

    // Verify Thoughts starts collapsed and expands on click
    const thoughtToggle = page.locator('.thought-toggle').first();
    await expect(thoughtToggle).toHaveAttribute('aria-expanded', 'false');
    await thoughtToggle.click();
    await expect(thoughtToggle).toHaveAttribute('aria-expanded', 'true');
    await thoughtToggle.click();

    // Capture AI Studio dark screenshot on Chromium for side-by-side comparison
    if (engine === 'chromium') {
      await page.screenshot({ path: path.join(ARTIFACT_DIR, 'aistudio_dark_1920.png') });
    }

    // 2. Test Find in Conversation (repurposed bottom box)
    const findInput = page.locator('.ais-find-input');
    await findInput.fill('SQLite');
    await expect(page.locator('.ais-match-count')).toContainText('/ ');
    await findInput.press('Enter');
    await expect(page.locator('mark.find-hit-active')).toBeVisible();

    // 3. Minimal conversation lacking optional fields (no tokens, no timestamps, no run settings)
    await page.goto('/#/ai_studio/c/conv-neutral-minimal');
    await expect(page.locator('.ais-conv-heading')).toHaveText(
      'Minimal Backup Without Optional Metadata',
    );
    await expect(page.locator('.ais-token-count')).toHaveCount(0);
    await expect(page.locator('.ais-right-panel')).toHaveCount(0);
    await expect(page.locator('.turn-timestamp')).toHaveCount(0);

    // 4. 400-turn conversation Virtual Scroll check (DOM keeps < 30 rendered turns, Turn Rail jumps smoothly)
    await page.goto('/#/ai_studio/c/conv-neutral-long');
    await expect(page.locator('.ais-conv-heading')).toHaveText(
      'Long Session Virtual Scroll Stress Test (400 Turns)',
    );
    const renderedCount = await page.locator('.turn-row').count();
    expect(renderedCount).toBeGreaterThan(2);
    expect(renderedCount).toBeLessThan(35);

    // Jump near the end (~turn 350+) via Turn Rail
    const railTicks = page.locator('.rail-tick');
    const tickCount = await railTicks.count();
    expect(tickCount).toBeLessThanOrEqual(64);
    const targetTick = railTicks.nth(Math.floor(tickCount * 0.85));
    const expectedTurn = await targetTick.getAttribute('data-rail-turn');
    await targetTick.click();
    await expect(page.locator(`[data-turn-index="${expectedTurn}"]`)).toBeVisible();

    // 5. Antigravity Mode Empty State @ 1920x1080 (exact reference dimensions)
    await page.setViewportSize({ width: 1920, height: 1080 });
    await page.goto('/#/antigravity');
    await expect(page.locator('.ag-empty-heading')).toHaveText('Pick a conversation to revisit');
    if (engine === 'chromium') {
      await page.screenshot({ path: path.join(ARTIFACT_DIR, 'antigravity_empty_1920.png') });
    }

    // Open conversation in Antigravity mode and capture
    await page.goto('/#/antigravity/c/conv-neutral-1');
    await expect(page.locator('.ag-active-title')).toHaveText(
      'Memory Layout & Pagination Benchmark',
    );
    await expect(page.locator('.ag-model-label')).toHaveText('Sample Flash Preview');
    await expect(page.locator('.ag-model-label')).toHaveAttribute('title', 'sample-flash-preview');
    if (engine === 'chromium') {
      await page.screenshot({ path: path.join(ARTIFACT_DIR, 'antigravity_open_1920.png') });
    }

    // 6. Android Mobile Viewport (412x915) drawer check
    await page.setViewportSize({ width: 412, height: 915 });
    await page.goto('/#/ai_studio/c/conv-neutral-1');
    await expect(page.locator('.ais-mobile-only').first()).toBeVisible();
    if (engine === 'chromium') {
      await page.screenshot({ path: path.join(ARTIFACT_DIR, 'aistudio_android_412.png') });
    }
  });

  test('Export modal v3 controls (language, role filter, turn range), TR localization, keyboard shortcuts, and layered back bridge', async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 860 });
    await page.goto('/#/ai_studio/c/conv-neutral-1', { waitUntil: 'networkidle' });
    await expect(page.locator('.ais-conv-heading')).toHaveText('Memory Layout & Pagination Benchmark', {
      timeout: 10_000,
    });

    // Ctrl+E opens ExportModal in single-conversation mode
    await page.keyboard.press('Control+e');
    const dialog = page.locator('[role="dialog"]');
    await expect(dialog).toBeVisible();
    await expect(dialog.locator('[data-export-lang="en"]')).toBeVisible();
    await expect(dialog.locator('[data-export-lang="tr"]')).toBeVisible();
    await expect(dialog.locator('[data-export-role="all"]')).toBeVisible();
    await expect(dialog.locator('[data-export-role="user"]')).toBeVisible();
    await expect(dialog.locator('[data-export-role="model"]')).toBeVisible();
    await expect(dialog.locator('input.range-input')).toHaveCount(2);

    // Select Turkish output language, User-only role filter, and turn range 1..3
    await dialog.locator('[data-export-lang="tr"]').click();
    await dialog.locator('[data-export-role="user"]').click();
    await dialog.locator('input.range-input').nth(0).fill('1');
    await dialog.locator('input.range-input').nth(1).fill('3');

    // Escape closes ExportModal
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);

    // Ctrl+, opens SettingsModal and switches UI to Turkish
    await page.keyboard.press('Control+,');
    await expect(page.locator('[role="dialog"]')).toBeVisible();
    await page.locator('[role="dialog"] button', { hasText: 'Türkçe' }).click();
    await expect(page.locator('[role="dialog"] .dialog-title')).toHaveText('Ayarlar');
    await page.keyboard.press('Escape');
    await expect(page.locator('[role="dialog"]')).toHaveCount(0);

    // Reopen ExportModal with Ctrl+E and verify Turkish localization across labels & formats
    await page.keyboard.press('Control+e');
    await expect(page.locator('[role="dialog"]')).toContainText('Dosya biçimi');
    await expect(page.locator('[role="dialog"]')).toContainText('Çıktı dili');
    await expect(page.locator('[role="dialog"]')).toContainText('Tur aralığı');
    await expect(page.locator('[role="dialog"]')).toContainText('Sadece Kullanıcı');
    await expect(page.locator('[role="dialog"]')).toContainText('HTML (Çevrimdışı Okuyucu)');

    // Verify Android layered back handler bridge: modal -> conversation -> first back toast -> second back exit
    const step1 = await page.evaluate(() =>
      (window as unknown as { __AI_STUDIO_EXPORTER_HANDLE_BACK__: () => string }).__AI_STUDIO_EXPORTER_HANDLE_BACK__(),
    );
    expect(step1).toBe('handled');
    await expect(page.locator('[role="dialog"]')).toHaveCount(0);

    const step2 = await page.evaluate(() =>
      (window as unknown as { __AI_STUDIO_EXPORTER_HANDLE_BACK__: () => string }).__AI_STUDIO_EXPORTER_HANDLE_BACK__(),
    );
    expect(step2).toBe('handled');

    const step3 = await page.evaluate(() =>
      (window as unknown as { __AI_STUDIO_EXPORTER_HANDLE_BACK__: () => string }).__AI_STUDIO_EXPORTER_HANDLE_BACK__(),
    );
    expect(step3).toBe('handled');
    await expect(page.locator('.exp-toast')).toHaveText('Çıkmak için tekrar basın');

    const step4 = await page.evaluate(() =>
      (window as unknown as { __AI_STUDIO_EXPORTER_HANDLE_BACK__: () => string }).__AI_STUDIO_EXPORTER_HANDLE_BACK__(),
    );
    expect(step4).toBe('exit');
  });
});
