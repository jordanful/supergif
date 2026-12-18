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
  assert.equal(await methods.first().locator('option').count(), full ? 60 : 2);
  assert.equal(await methods.first().inputValue(), 'review-r2.5');
  assert.equal(await methods.last().inputValue(), 'gifski-100');
  assert.equal(await p.locator('svg circle').count(), 60);
  assert.equal(await p.locator('#measurements tbody tr').count(), 60);
  assert.equal(await p.locator('#bd-summary tbody tr').count(), 3);
  assert.equal(await p.locator('#bd-sensitivity tbody tr').count(), 3);
  assert.equal(await p.locator('#bd-csv').getAttribute('href'), 'BD_RATE.csv');
  const scores = p.locator('#bd-summary .headline');
  const original = await scores.allTextContents();
  assert(original.every(value => /^−[0-9]+\.\d\d%$/.test(value)));
  const coverage = p.locator('#bd-summary tbody tr td:nth-child(3)');
  assert.deepEqual(await coverage.allTextContents(), ['9 / 11', '7 / 11', '11 / 11']);
  await p.locator('#bd-breakdown summary').click();
  assert.equal(await p.locator('#bd-clips .narrow').count(), 2);
  assert.match(await p.locator('#bd-outcome').textContent(), /26 of 27.*2.87% more than gifsicle lossy80 on wiki/);
  await p.selectOption('#bd-range', 'common');
  assert.deepEqual(await coverage.allTextContents(), Array(3).fill('7 / 11'));
  assert.equal(await p.locator('#bd-clips .narrow').count(), 3);
  assert.notDeepEqual(await scores.allTextContents(), original);
  await p.selectOption('#bd-group', 'holdout');
  assert.deepEqual(await coverage.allTextContents(), Array(3).fill('1 / 3'));
  assert.deepEqual(await p.locator('#bd-summary tbody tr td:nth-child(4)').allTextContents(),
    Array(3).fill('—'));
  await p.selectOption('#bd-range', 'pair');
  for (const [name, size] of [['development', 8], ['holdout', 3], ['all', 11]]) {
    await p.selectOption('#bd-group', name);
    assert.equal(await p.locator('#bd-clips tbody tr').count(), size);
    assert((await p.locator('#bd-caption').textContent()).includes('all ' + size + ' clips'));
    if (name !== 'all') assert.notDeepEqual(await scores.allTextContents(), original);
  }
  assert.deepEqual(await scores.allTextContents(), original);
  await p.locator('#bd-breakdown summary').click();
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
  await p.locator('#bd-method summary').click();
  await p.locator('#bd-breakdown summary').click();
  assert(await p.locator('#bd-summary').evaluate(el => el.scrollWidth <= el.parentElement.clientWidth));
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  assert.deepEqual(errors, []);
  await p.close();
  console.log(browser.browserType().name(), full ? 'full cache' : 'bundled pairs', 'passed');
}

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'supergif examples '));
  try {
    for (const name of ['REPORT.html','BD_RATE.csv','examples','CORPUS.md']) {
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
