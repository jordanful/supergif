// Test the report in a checkout with just the bundled assets and, when
// available, in the original workspace with the full benchmark cache.
const {chromium, webkit} = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const {pathToFileURL, fileURLToPath} = require('node:url');

async function verify(browser, dir, full) {
  const p = await browser.newPage({reducedMotion: 'no-preference'});
  const errors = [];
  p.on('pageerror', error => errors.push(error.message));
  await p.goto(pathToFileURL(path.join(dir, 'REPORT.html')).href);
  const loaded = () => p.waitForFunction(() => {
    const imgs = [...document.querySelectorAll('#pair img')];
    return imgs.length === 2 && imgs.every(x => x.complete && x.naturalWidth);
  }, null, {timeout: 7000});
  await loaded();
  const clip = p.locator('#clip');
  const methods = p.locator('figure select');
  const imgs = p.locator('#pair img');
  assert.equal(await p.locator('#clip option').count(), full ? 11 : 3);
  assert.equal(await methods.first().locator('option').count(), full ? 29 : 2);
  assert.equal(await methods.first().inputValue(), 'review-r2.5');
  assert.equal(await methods.last().inputValue(), 'gifski-100');
  assert.equal(await p.locator('svg circle').count(), 29);
  const first = await imgs.first().screenshot();
  await p.waitForTimeout(1150);
  assert(!first.equals(await imgs.first().screenshot()), 'example did not animate');
  const before = await imgs.first().getAttribute('src');
  await p.locator('#restart').click();
  await loaded();
  assert.notEqual(await imgs.first().getAttribute('src'), before);
  await p.locator('#toggle').click();
  assert.equal(await imgs.count(), 0);
  await p.locator('#toggle').click();
  await loaded();
  if (full) {
    await methods.last().selectOption('ff-256-sierra2_4a');
    await p.selectOption('#sample', {label:'train'});
    await loaded();
    assert.equal(await imgs.last().evaluate(im => im.naturalHeight), 480);
    assert.match(await imgs.last().getAttribute('src'), /train-.*ff-256-sierra2_4a.gif/);
  }
  await clip.selectOption({label:'Wikipedia screen recording'});
  await loaded();
  assert.equal(await p.locator('#sample option:checked').textContent(), 'wiki');
  assert.equal(await imgs.first().evaluate(im => im.naturalWidth), 854);
  for (const link of await p.locator('[download]').all()) {
    assert(fs.statSync(fileURLToPath(await link.evaluate(a => a.href))).size > 0);
  }
  await p.setViewportSize({width:390, height:850});
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  assert.deepEqual(errors, []);
  await p.close();
  console.log(browser.browserType().name(), full ? 'full cache' : 'bundled pairs', 'passed');
}

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'supergif examples '));
  try {
    for (const name of ['REPORT.html','examples','CORPUS.md']) {
      fs.cpSync(name, path.join(dir,name), {recursive:true});
    }
    for (const engine of [chromium, webkit]) {
      const browser = await engine.launch(engine === chromium ? {channel:'chrome'} : {});
      try {
        await verify(browser, dir, false);
        if (process.argv.includes('--full')) await verify(browser, process.cwd(), true);
      } finally { await browser.close(); }
    }
  } finally { fs.rmSync(dir, {recursive:true, force:true}); }
})().catch(error => {console.error(error);process.exitCode=1;});
