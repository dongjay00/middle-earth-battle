// Captures the web frames as transparent PNGs for the mobile app, then converts them to WebP.
// 1) npm run dev (port 5317)   2) sh tools/run-ego.sh tools/export-app-art.mjs apps/mobile/assets/ui   3) node tools/webp-app-art.mjs
// Each element marked data-export on the #appexport page (apps/web/src/ui/AppExport.tsx) becomes apps/mobile/assets/ui/<name>.png at 3×.
// OUT is filled in by the runner (tools/run-ego.sh), which pipes this file to ego-browser.
const OUT = globalThis.OUT_DIR ?? '__OUT__';
const task = await taskSpace('middle-earth-battle appexport');
const page = task.page('p1');
await page.cdp('Emulation.setDeviceMetricsOverride', { width: 1600, height: 1000, deviceScaleFactor: 3, mobile: false });
await page.cdp('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
await page.goto('http://localhost:5317/#appexport');
await page.reload();
await page.waitForTimeout(2500);
const boxes = await page.evaluate(() => [...document.querySelectorAll('[data-export]')].map((e) => {
  const r = e.getBoundingClientRect();
  return { name: e.dataset.export, x: r.left + scrollX, y: r.top + scrollY, w: r.width, h: r.height };
}));
const fs = await import('node:fs/promises');
for (const b of boxes) {
  const r = await page.cdp('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true, clip: { x: b.x, y: b.y, width: b.w, height: b.h, scale: 1 } });
  await fs.writeFile(`${OUT}${b.name}.png`, Buffer.from(r.data, 'base64'));
}
await task.finish({ keep: [] });
console.log(`${boxes.length} pieces written to ${OUT}`);
