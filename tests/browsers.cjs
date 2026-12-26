// Headless playback check using real compositor screenshots (canvas freezes GIFs).
const {chromium, firefox, webkit} = require("playwright");
const {PNG} = require("pngjs");
const {execFileSync} = require("node:child_process");
const fs = require("node:fs");
const assert = require("node:assert/strict");

const dir = "work/browser";
fs.mkdirSync(dir, {recursive: true});
const raw = Buffer.alloc(120 * 80 * 3 * 20);
for(let t=0; t<20; t++) {
  for(let y=0; y<80; y++) for(let x=0; x<120; x++) {
    const offset = (t*120*80 + y*120 + x)*3;
    const tick = Math.floor(x/6);
    raw[offset + (y<40 ? (tick===t ? 0:2) : 1)] = 255;
  }
}
const header = Buffer.from("P6\n120 80\n255\n");
const stride = 120 * 80 * 3;
const chunks = [];
for (let t = 0; t < 20; t++) {
  chunks.push(header, raw.subarray(t * stride, (t + 1) * stride));
}
fs.writeFileSync(dir+"/clock.ppm", Buffer.concat(chunks));
const ts = ["# timecode format v2", ...Array.from({length: 20}, (_, i) => String(i * 50))].join("\n") + "\n";
fs.writeFileSync(dir+"/clock.ts", ts);
execFileSync("target/release/supergif", ["--ppm",dir+"/clock.ppm","--timestamps",dir+"/clock.ts",dir+"/clock.gif"]);
const gif = fs.readFileSync(dir+"/clock.gif").toString("base64");

async function check(engine, options) {
  if (engine===firefox) {
    const home = require("node:path").resolve(dir,"test-home");
    fs.mkdirSync(home+"/Library/Application Support/Firefox/Profiles", {recursive:true});
    options.env={...process.env, HOME:home, CFFIXED_USER_HOME:home};
  }
  const browser = await engine.launch(options);
  try {
    const page = await browser.newPage({viewport:{width:120,height:80}});
    await page.setContent('<body style="margin:0"><img src="data:image/gif;base64,'+gif+'">');
    await page.locator("img").evaluate(im => im.decode());
    const ticks = [];
    const start = performance.now();
    while(performance.now()-start<3400) {
      const {width, data} = PNG.sync.read(await page.screenshot({timeout:5000}));
      const ms = performance.now()-start;
      assert.equal(width,120);
      const red = [];
      for(let k=0;k<20;k++) {
        const i = (20*width+6*k+3)*4;
        assert(data[i+40*width*4+1]>200, "static area was lost");
        if(data[i]>200) red.push(k);
        else assert(data[i+2]>200, "uncleared moving marker");
      }
      assert.equal(red.length,1);
      if(!ticks.length || red[0]!==ticks.at(-1)[0]) ticks.push([red[0],ms]);
    }
    let advance=0;
    for(let i=1;i<ticks.length;i++) advance+=(ticks[i][0]-ticks[i-1][0]+20)%20;
    const fps = advance*1000/(ticks.at(-1)[1]-ticks[0][1]);
    console.log(options.channel || engine.name(),browser.version(),ticks.length,"transitions sampled,",fps.toFixed(2),"fps");
    // This tolerance is for asynchronous screenshot sampling. The format
    // tests separately require every centisecond value to match exactly.
    assert(ticks.length>10 && Math.abs(fps-20)<1.5);
  } finally {
    await browser.close();
  }
}
(async()=>{
  for(const [engine, options] of [[chromium,{channel:"chrome"}],[firefox,{}],[webkit,{}]]) {
    try {await check(engine,options);}
    catch(e){ console.error(e);process.exitCode=1; }
  }
})();
