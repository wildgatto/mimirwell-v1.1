import path from 'path';
import { fileURLToPath } from 'url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const artifactsDir = path.resolve(__dirname, '../artifacts');

const HUBS = [
  'command',
  'cash',
  'portfolio',
  'goals',
  'retirement',
  'property',
  'business',
  'vault',
];

describe('Core UI Smoke & Visual Capture', () => {
  it('renders all primary hubs cleanly without runtime errors', async () => {
    await browser.pause(1000);

    for (let i = 0; i < HUBS.length; i++) {
      const hub = HUBS[i];
      const navBtn = await $(`[data-testid="nav-${hub}"]`);
      await navBtn.waitForExist({ timeout: 5000 });
      await navBtn.click();
      await browser.waitUntil(
        async () => (await $$('.toast')).length === 0,
        { timeout: 8000 },
      );
      await browser.pause(300);

      const idx = String(i + 1).padStart(2, '0');
      await browser.saveScreenshot(path.join(artifactsDir, `${idx}-${hub}.png`));
    }
  });
});
