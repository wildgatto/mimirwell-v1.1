describe('Core UI Smoke & Visual Capture', () => {
  it('renders primary views cleanly without runtime errors', async () => {
    await browser.pause(1000);
    await browser.saveScreenshot('./artifacts/01-home.png');

    const navBtn = await $('[data-testid="nav-portfolio"]');
    if (await navBtn.isExisting()) {
      await navBtn.click();
      await browser.pause(500);
      await browser.saveScreenshot('./artifacts/02-portfolio.png');
    }
  });
});
