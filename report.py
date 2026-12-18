#!/usr/bin/env python3
"""Create a rate/distortion plot and a two-up viewer for the measured GIFs."""
import argparse
import csv
import filecmp
import hashlib
import json
import os
import shutil
from pathlib import Path
from urllib.parse import quote

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--prefix', default='review-r', help='Supergif run name prefix')
ap.add_argument('--output', type=Path, default='REPORT.html')
ap.add_argument('--samples', type=Path, default=Path('samples'))
ap.add_argument('--csv', type=Path, default=Path('RESULTS.csv'))
ap.add_argument('--bundle-examples', action='store_true',
                help='copy the edit, orbit and wiki comparison pairs beside the report')
args = ap.parse_args()


def url(path):
    return quote(Path(os.path.relpath(path, args.output.parent)).as_posix())


def gif_asset(root, clip, result):
    # Compare file contents when using an existing example. Stale copies must
    # never be paired with scores from a different run of the same name.
    method = result['name']
    gif = root / (method + '.gif')
    if not gif.is_file() or gif.stat().st_size != result['bytes']:
        return None
    if clip in ('edit', 'wiki', 'orbit') and method in (args.prefix + '2.5', 'gifski-100'):
        bundled = args.output.parent / 'examples' / root.name / gif.name
        if args.bundle_examples:
            bundled.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(gif, bundled)
        if bundled.is_file() and filecmp.cmp(gif, bundled, shallow=False):
            return [url(bundled), True]
    return [url(gif), False]

held_out = ['aerial', 'flight', 'terminal']
records = []
sets = []
for source in sorted(args.samples.rglob('*')):
    if not source.is_file():
        continue
    with source.open('rb') as stream:
        digest = hashlib.file_digest(stream, 'sha256').hexdigest()[:12]
    root = Path('work/full')/(source.stem + '-' + digest)
    if not root.exists():
        continue
    points = {}
    media = {}
    for path in sorted(root.glob('*.json')):
        x = json.loads(path.read_text())
        name = x['name']
        if name.startswith((args.prefix, 'final-r', 'prev-r', 'ff-', 'lossy80-', 'gifski-')):
            points[name] = [x['bytes']/1000, x['d'], x['flicker'], x['seconds'], x['p95']]
            asset = gif_asset(root, source.stem, x)
            if asset:
                media[name] = asset
            encoder = ('1f7144f' if name.startswith('prev-r') else
                       '83c3747' if name.startswith('final-r') else x['revision'])
            records.append([source.name, digest, 'holdout' if source.stem in held_out else 'development',
                            name, encoder, x['bytes'], x['d'], x['p95'], x['flicker'],
                            x['static'], x['seconds']])
    if points:
        sets.append([source.stem, points, media])
if not sets:
    ap.error('run the baseline and release sweep first')
with args.csv.open('w', newline='') as out:
    writer = csv.writer(out, lineterminator='\n')
    writer.writerow(['clip','sha256_prefix','split','method','revision','bytes','dssim_x1000',
                     'p95_dssim_x1000','flicker','static_pixels','seconds'])
    writer.writerows(records)
data = json.dumps([sets, args.prefix, held_out, url(Path('CORPUS.md'))], ensure_ascii=True).replace('<', r'\u003c')
page = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Supergif · Rate and distortion</title>
<style>
body{margin:min(3vw,36px) auto;padding:0 4vw;max-width:1100px;color:#142838;background:#fbfbf8;font:16px/1.5 system-ui}
h1{font-size:clamp(28px,5vw,46px);line-height:1.1;letter-spacing:-.04em;margin:.2em 0}
header{border-top:5px solid #142838;padding-top:18px}
small{font-weight:650;letter-spacing:.12em;color:#23645c}
.controls{display:flex;gap:18px;flex-wrap:wrap;margin:26px 0 16px}
select{font:inherit;color:inherit;border:1px solid #a7b4bc;border-radius:6px;background:white;padding:6px}
label{display:grid;gap:4px;font-size:14px;font-weight:600}
.legend{display:flex;flex-wrap:wrap;gap:18px;font-size:14px;font-weight:bold}
svg{width:100%;font:14px system-ui;overflow:visible}
text{fill:#405665}circle:hover,circle:focus{stroke:#101d30;stroke-width:3}
#details{min-height:1.6em;padding:10px;background:#e6f2ed;border-left:4px solid #00786d}
table{border-collapse:collapse;width:100%;font-size:14px;font-variant-numeric:tabular-nums}
td,th{text-align:right;padding:7px;border-bottom:1px solid #d7e1de;white-space:nowrap}
td:first-child,th:first-child{text-align:left}tr.active{background:#e6f2ed}
h2{font-size:clamp(21px,3vw,27px);line-height:1.2;letter-spacing:-.025em;margin:0}
#examples{border-block:1px solid #c6d4ce;margin:22px 0 28px;padding:19px 0}
.tools,.foot,.stats{display:flex;flex-wrap:wrap;align-items:center;gap:8px 14px}
.tools h2{margin-right:auto}
.tools label{display:flex;align-items:center;gap:8px}
button{font:600 14px system-ui;color:#1d544f;border:1px solid #a7b4bc;border-radius:6px;background:transparent;padding:8px 12px;cursor:pointer}
button:hover{background:#e6f2ed}
#pair{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px;margin:16px 0 0}
#pair[hidden]{display:none}
figure{margin:0;min-width:0;border-top:3px solid var(--accent);padding-top:10px}
figure select{width:100%;font-weight:650;color:var(--accent);font-size:15px}
a{color:#176961;text-underline-offset:3px}
.stage{display:grid;place-items:center;margin-top:10px;background:#15232c;border-radius:5px;overflow:hidden;min-height:100px}
.stage img{display:block;max-width:100%;height:auto;max-height:480px}
.stage[hidden]{display:none}
.stats,.foot{font-size:14px;font-variant-numeric:tabular-nums;color:#405665}
.stats{margin-top:8px;gap:4px 12px}
.stats strong{color:#142838;font-size:16px}
.stats a{margin-left:auto}
.foot{justify-content:space-between;margin:12px 0 0}
#examples p{margin:12px 0 0}
@media(max-width:720px){#pair{grid-template-columns:minmax(0,1fr)}.tools h2{flex-basis:100%}
.tools label{min-width:0;flex-wrap:wrap}.tools select{max-width:100%}select{font-size:16px}.stats a{margin-left:0}}
</style>
<header><small>SUPERGIF &nbsp; / &nbsp; FULL RESOLUTION &nbsp; / &nbsp; 20 FPS</small>
<h1>Size versus visual error</h1>
<p>Smaller files sit farther left. Lower error sits closer to the bottom. Compare the current encoder with the earlier i20 and i44 builds, or inspect a single clip.</p></header>
<section id="examples" aria-labelledby="example-title" hidden>
<div class="tools">
<h2 id="example-title">Compare GIFs</h2>
<label>Clip <select id="clip"></select></label>
<button id="restart" type="button">Restart both</button>
<button id="toggle" type="button" aria-controls="pair">Hide GIFs</button>
</div>
<div id="pair">
<figure><select aria-label="First encoder"></select><div class="preview"></div></figure>
<figure><select aria-label="Second encoder"></select><div class="preview"></div></figure>
</div>
<div class="foot"><span id="caption"></span><a id="credits" target="_blank" rel="noopener">Footage credits and licenses</a></div>
</section>
<h2>Rate–distortion curves</h2>
<div class="controls"><label>Source<select id="sample"></select></label>
<label>Vertical axis<select id="metric"><option value="1">DSSIM × 1,000</option><option value="2">Static-region flicker</option><option value="4">95th percentile DSSIM × 1,000</option></select></label></div>
<div class="legend" id="legend"></div>
<svg viewBox="0 0 900 405" role="img" aria-label="File size and error per encoder"></svg>
<div id="details" aria-live="polite">Hover or focus a point for measurements.</div>
<p>Axes use logarithmic spacing for file size and log(1 + error) for distortion. Lines connect measured size and error frontier points within each encoder. Individual dots include dominated settings. Totals use summed decimal KB and unweighted mean clip errors, including the mean of per-clip 95th percentiles.</p>
<div style="overflow:auto"><table><thead><tr><th>Setting</th><th>KB</th><th>DSSIM × 1,000</th><th>Flicker</th><th>Encode s</th><th>p95 × 1,000</th></tr></thead><tbody></tbody></table></div>
<p>Gifsicle consumes the corresponding FFmpeg GIF. Its elapsed time excludes the first encode. Times exclude preparation and scoring and include concurrent runs. Use the paired timings in the log for speed comparisons.</p>
<script>
const [sets,prefix,heldOut,credits]=__DATA__;
const clips=sets.slice();
const q=s=>document.querySelector(s);
const colors=['#00776e','#2261bd','#bf5411','#703daf','#687380','#ae3465'];
const labels=['Supergif','FFmpeg','gifsicle lossy80','gifski','Supergif i20','Supergif i44'];
const group=k=>k.startsWith(prefix)?0:k.startsWith('ff-')?1:k.startsWith('lossy80-')?2:k.startsWith('prev-r')?4:k.startsWith('final-r')?5:3;
const title=k=>group(k)===0?'Supergif · rate '+k.slice(prefix.length):group(k)===4?'Supergif i20 · rate '+k.slice(6):group(k)===5?'Supergif i44 · rate '+k.slice(7):k;
const aggregate=(label,clips)=>{
 const total={};
 for(const k in clips[0][1]){
   if(!clips.every(s=>s[1][k]))continue;
   total[k]=[0,1,2,3,4].map(j=>clips.some(s=>s[1][k][j]===null)?null:clips.reduce((sum,s)=>sum+s[1][k][j],0)/([1,2,4].includes(j)?clips.length:1));
 }
 return [label+' ('+clips.length+')',total];
};
const all=aggregate('All clips',sets);
const hold=sets.filter(([name])=>heldOut.includes(name));
const dev=sets.filter(([name])=>!heldOut.includes(name));
if(hold.length && dev.length)sets.unshift(aggregate('Development',dev),aggregate('Held out',hold));
sets.unshift(all);
sets.forEach(([name],i)=>q('#sample').add(new Option(name,i)));
labels.forEach((l,i)=>{const label=document.createElement('span');label.style.color=colors[i];label.textContent='● '+l;q('#legend').append(label)});
function draw(){
 const m=Number(q('#metric').value), entries=Object.entries(sets[Number(q('#sample').value)][1]);
 const svg=q('svg');svg.replaceChildren();q('tbody').replaceChildren();q('#details').textContent='Hover or focus a point for measurements.';
 const points=entries.filter(([k,v])=>v[m]!==null);
 if(!points.length){q('#details').textContent='No observations';return;}
 const node=(name,attrs,text='')=>{const n=document.createElementNS('http://www.w3.org/2000/svg',name);for(const key in attrs)n.setAttribute(key,attrs[key]);n.textContent=text;svg.append(n);return n};
 const xs=points.map(([,v])=>Math.log(v[0])),ys=points.map(([,v])=>Math.log1p(v[m]));
 const a=Math.min(...xs)-.04,b=Math.max(...xs)+.04,c=Math.max(...ys)*1.06||1;
 const x=v=>74+795*(Math.log(v[0])-a)/(b-a),y=v=>345-313*Math.log1p(v[m])/c;
 for(let j=0;j<=5;j++){
   const yy=345-313*j/5,xx=74+795*j/5;
   node('path',{d:'M74 '+yy+'H869 M'+xx+' 32V345',stroke:'#d7e1de'});
   node('text',{x:65,y:yy+5,'text-anchor':'end'},Math.expm1(c*j/5).toFixed(2));
   node('text',{x:xx,y:369,'text-anchor':'middle'},Math.exp(a+(b-a)*j/5).toFixed(0));
 }
 node('text',{x:74,y:16},q('#metric').selectedOptions[0].text);
 node('text',{x:470,y:397,'text-anchor':'middle'},'File size (KB)');
 for(let g=labels.length-1;g>=0;g--){
   const groupData=points.filter(([k])=>group(k)===g).sort((a,b)=>a[1][0]-b[1][0]);
   let low=Infinity;const line=[];
   for(const [,v] of groupData)if(v[m]<low){line.push(x(v)+','+y(v));low=v[m];}
   node('polyline',{points:line.join(' '),stroke:colors[g],'stroke-width':g?1.7:3,fill:'none'});
 }
 for(const [k,v] of entries.sort((a,b)=>group(a[0])-group(b[0])||a[1][0]-b[1][0])){
   const row=q('tbody').insertRow(),g=group(k);
   const cells=[title(k),...v.map((n,j)=>n===null?'—':n.toFixed(j===0?1:4))];
   cells.forEach(t=>row.insertCell().textContent=t);row.cells[0].style.color=colors[g];
   if(k===prefix+'1')row.className='active';
   if(v[m]===null)continue;
   const dot=node('circle',{cx:x(v),cy:y(v),r:g?5.5:7,fill:colors[g],stroke:'white','stroke-width':1.3,tabindex:0,'aria-label':title(k)});
   const show=()=>q('#details').textContent=cells[0]+' · '+cells[1]+' KB · '+cells[2]+' DSSIM × 1,000 · '+cells[3]+' flicker · '+cells[5]+' p95';
   dot.onmouseenter=dot.onfocus=row.onmouseenter=show;
   if(k===prefix+'1')show();
 }
}
const clip=q('#clip'), pair=q('#pair'), panels=[...pair.querySelectorAll('figure')];
const descriptions={
  edit:'Four scene cuts',surf:'Body surfing',aerial:'Aerial surfing',train:'Train in Hanoi',
  sunset:'Sunset time-lapse',flight:'Flight over clouds',wiki:'Wikipedia screen recording',
  terminal:'Terminal screen recording',orbit:'Gradient and moving grid',elephant:'Elephant',egret:'Great egret'
};
const methodName=k=>{
  if(group(k)===3)return 'gifski · Q'+k.slice(7);
  if(group(k)===1 || group(k)===2){
    const [,n,dither]=k.split('-');
    return (group(k)===1?'FFmpeg':'gifsicle lossy80')+' · '+n+' · '+(dither==='none'?'no dither':dither);
  }
  return title(k);
};
q('#credits').href=credits;
pair.hidden=!!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
let local=false, play=0;
const available=([,,assets])=>Object.keys(assets).filter(k=>local || assets[k][1]);
const selected=()=>clips[Number(clip.value)];
function renderPair(){
  const [name,points,assets]=selected();
  const caption=q('#caption');
  caption.textContent='Full-resolution encodes · Click a GIF to open it at native size.';
  q('#restart').disabled=pair.hidden;
  q('#toggle').textContent=pair.hidden?'Show GIFs':'Hide GIFs';
  q('#toggle').setAttribute('aria-expanded',String(!pair.hidden));
  const version=++play;
  for(const panel of panels){
    const k=panel.querySelector('select').value;
    const box=panel.querySelector('.preview');
    box.replaceChildren();
    if(pair.hidden)continue;
    const [kb,d,f]=points[k],path=assets[k][0];
    panel.style.setProperty('--accent',colors[group(k)]);
    const anchor=document.createElement('a'),img=new Image();
    anchor.href=path;anchor.className='stage';anchor.target='_blank';anchor.rel='noopener';
    img.alt=(descriptions[name] || name)+' · '+methodName(k);
    const stats=document.createElement('figcaption');
    stats.className='stats';
    const size=document.createElement('strong'),score=document.createElement('span');
    const flicker=document.createElement('span'),link=document.createElement('a');
    size.textContent=kb>=1000?(kb/1000).toFixed(2)+' MB':kb.toFixed(1)+' KB';
    score.textContent=d.toFixed(3)+' DSSIM × 1,000';
    flicker.textContent=(f===null?'—':f.toFixed(3))+' flicker';
    link.href=path;link.download=name+'-'+k+'.gif';link.textContent='Save GIF';
    stats.append(size,score,flicker,link);
    img.onload=()=>{
      if(version===play)caption.textContent=img.naturalWidth+' × '+img.naturalHeight+' px · Click a GIF to open it at native size.';
    };
    img.onerror=()=>{
      if(version!==play)return;
      const p=document.createElement('p');
      p.textContent='This GIF is missing. Restore the benchmark files or choose another setting.';
      box.replaceChildren(p);
    };
    anchor.append(img);box.append(anchor,stats);
    // Give both decoders fresh image resources whenever a comparison changes.
    img.src=path+'?play='+version;
  }
}
function chooseClip(reload=true){
  const keys=available(selected()).sort((a,b)=>group(a)-group(b) || a.localeCompare(b,'en',{numeric:true}));
  const defaults=[prefix+'2.5','gifski-100'];
  panels.forEach((panel,i)=>{
    const sel=panel.querySelector('select'),prior=sel.value;
    sel.replaceChildren(...keys.map(k=>new Option(methodName(k),k)));
    sel.value=[prior,defaults[i],keys[i],keys[0]].find(k=>keys.includes(k));
    sel.onchange=renderPair;
  });
  if(reload)renderPair();
}
function populate(){
  const previous=clip.value;
  clip.replaceChildren();
  const order=Object.keys(descriptions);
  const rank=name=>order.includes(name)?order.indexOf(name):order.length;
  for(const entry of clips.slice().sort(([a],[b])=>rank(a)-rank(b))){
    if(available(entry).length)clip.add(new Option(descriptions[entry[0]] || entry[0],clips.indexOf(entry)));
  }
  if(!clip.options.length)return;
  q('#examples').hidden=false;
  if(previous)clip.value=previous;
  chooseClip(!previous);
}
clip.onchange=()=>{chooseClip();q('#sample').value=sets.indexOf(selected());draw()};
q('#restart').onclick=renderPair;
q('#toggle').onclick=()=>{pair.hidden=!pair.hidden;renderPair()};
q('#metric').onchange=draw;
q('#sample').onchange=()=>{
  draw();
  const entry=sets[Number(q('#sample').value)];
  if(clips.includes(entry) && available(entry).length){
    clip.value=clips.indexOf(entry);chooseClip();
  }
};
draw();
// A checkout can contain the featured pairs without the local benchmark cache.
// Test the smallest additional file before offering the extra comparisons.
const extra=clips.flatMap(([,points,assets])=>Object.entries(assets)
  .filter(([,a])=>!a[1]).map(([key,a])=>[points[key][0],a[0]])).sort((a,b)=>a[0]-b[0]);
if(extra.length && clips.some(entry=>available(entry).length)){
  populate();
  const probe=new Image();
  probe.onload=()=>{local=true;populate()};
  probe.src=extra[0][1];
}else{
  local=true;populate();
}

</script></html>"""
args.output.write_text(page.replace('__DATA__', data))
