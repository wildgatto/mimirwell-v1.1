import path from 'path';
import { fileURLToPath } from 'url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const artifactsDir = path.resolve(__dirname, '../artifacts');

describe('Deep Hub Sub-Tab & UI Flows', () => {
  it('navigates Cash & Flow sub-tabs cleanly', async () => {
    const cashBtn = await $('[data-testid="nav-cash"]');
    await cashBtn.waitForExist({ timeout: 5000 });
    await cashBtn.click();
    await browser.pause(500);

    const subTabs = ['Register', 'Rules', 'Budgets', 'Insights', 'Sankey'];
    for (const label of subTabs) {
      const tab = await $(`button*=${label}`);
      if (await tab.isExisting()) {
        await tab.click();
        await browser.pause(400);
      }
    }
    await browser.saveScreenshot(path.join(artifactsDir, '09-cash-subtabs.png'));
  });

  it('navigates Portfolio sub-tabs cleanly', async () => {
    const portBtn = await $('[data-testid="nav-portfolio"]');
    await portBtn.waitForExist({ timeout: 5000 });
    await portBtn.click();
    await browser.pause(500);

    const subTabs = ['Screener', 'Tax Lots'];
    for (const label of subTabs) {
      const tab = await $(`button*=${label}`);
      if (await tab.isExisting()) {
        await tab.click();
        await browser.pause(400);
      }
    }
    await browser.saveScreenshot(path.join(artifactsDir, '10-portfolio-subtabs.png'));
  });
});
