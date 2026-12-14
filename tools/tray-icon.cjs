// Run from the source root with Playwright Core and Edge. The build uses the
// checked-in ICO, so it doesn't require a browser or JavaScript runtime.
const fs = require("node:fs");
const { chromium } = require("playwright-core");

(async () => {
  const svg = fs.readFileSync("ui/tray.svg", "utf8");
  const sizes = [16, 20, 24, 28, 32, 36, 40, 44, 48, 56, 64, 80, 96];
  const browser = await chromium.launch({
    channel: "msedge",
    headless: true,
    args: [
      "--disable-background-networking",
      "--disable-sync",
      "--no-first-run",
    ],
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 128, height: 128 },
    });
    await page.route("**/*", (r) => r.abort());
    const header = Buffer.alloc(6 + 16 * sizes.length);
    header.writeUInt16LE(1, 2);
    header.writeUInt16LE(sizes.length, 4);
    const parts = [header];
    let offset = header.length;
    for (const [i, size] of sizes.entries()) {
      await page.setContent(
        "<style>body{margin:0}svg{display:block;width:" +
          size +
          "px}</style>" +
          svg,
      );
      const png = await page.screenshot({
        omitBackground: true,
        clip: { x: 0, y: 0, width: size, height: size },
      });
      const entry = 6 + i * 16;
      header[entry] = header[entry + 1] = size;
      header.writeUInt16LE(1, entry + 4);
      header.writeUInt16LE(32, entry + 6);
      header.writeUInt32LE(png.length, entry + 8);
      header.writeUInt32LE(offset, entry + 12);
      parts.push(png);
      offset += png.length;
    }
    fs.writeFileSync("ui/tray.ico", Buffer.concat(parts));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
