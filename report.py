#!/usr/bin/env python3
"""Create a self-contained rate/distortion plot from the full benchmark cache."""
import argparse
import json
from pathlib import Path

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--prefix', default='release-r', help='Supergif run name prefix')
ap.add_argument('--output', type=Path, default='REPORT.html')
args = ap.parse_args()
sets = []
for root in sorted(Path('work/full').glob('*')):
    points = {}
    for path in sorted(root.glob('*.json')):
        x = json.loads(path.read_text())
        name = x['name']
        if name.startswith((args.prefix, 'ff-', 'lossy80-', 'gifski-')):
            points[name] = [x['bytes']/1000, x['d'], x['flicker'], x['seconds']]
    if points:
        sets.append([root.name.rsplit('-', 1)[0], points])
if not sets:
    ap.error('run the baseline and release sweep first')
data = json.dumps([sets, args.prefix], ensure_ascii=True).replace('<', r'\u003c')
page = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Supergif · Rate and distortion</title>
<style>
body{margin:4vw auto;padding:0 4vw;max-width:1100px;color:#142838;background:#fbfbf8;font:16px/1.5 system-ui}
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
</style>
<header><small>SUPERGIF &nbsp; / &nbsp; FULL RESOLUTION &nbsp; / &nbsp; 20 FPS</small>
<h1>Size versus visual error</h1>
<p>Smaller files sit farther left. Lower error sits closer to the bottom. Compare individual clips to see where the ranking changes.</p></header>
<div class="controls"><label>Source<select id="sample"></select></label>
<label>Vertical axis<select id="metric"><option value="1">DSSIM × 1,000</option><option value="2">Static-region flicker</option></select></label></div>
<div class="legend" id="legend"></div>
<svg viewBox="0 0 900 405" role="img" aria-label="File size and error per encoder"></svg>
<div id="details" aria-live="polite">Hover or focus a point for measurements.</div>
<p>Axes use logarithmic spacing for file size and log(1 + error) for distortion. Lines connect measured size and error frontier points within each encoder. Individual dots include dominated settings. Totals use summed decimal KB and unweighted mean clip errors.</p>
<div style="overflow:auto"><table><thead><tr><th>Setting</th><th>KB</th><th>DSSIM × 1,000</th><th>Flicker</th><th>Encode s</th></tr></thead><tbody></tbody></table></div>
<p>Gifsicle consumes the corresponding FFmpeg GIF. Its elapsed time excludes the first encode. All timings exclude input preparation and scoring.</p>
<script>
const [sets,prefix]=__DATA__;
const q=s=>document.querySelector(s);
const colors=['#00776e','#2261bd','#bf5411','#703daf'];
const labels=['Supergif','FFmpeg','gifsicle lossy80','gifski'];
const group=k=>k.startsWith(prefix)?0:k.startsWith('ff-')?1:k.startsWith('lossy80-')?2:3;
const title=k=>group(k)===0?'Supergif · rate '+k.slice(prefix.length):k;
const total={};
for(const k in sets[0][1]){
 if(!sets.every(s=>s[1][k]))continue;
 total[k]=[0,1,2,3].map(j=>sets.some(s=>s[1][k][j]===null)?null:sets.reduce((sum,s)=>sum+s[1][k][j],0)/([1,2].includes(j)?sets.length:1));
}
sets.unshift(['All clips',total]);
sets.forEach(([name],i)=>q('#sample').add(new Option(name,i)));
labels.forEach((l,i)=>{const label=document.createElement('span');label.style.color=colors[i];label.textContent='● '+l;q('#legend').append(label)});
function draw(){
 const m=Number(q('#metric').value), entries=Object.entries(sets[Number(q('#sample').value)][1]);
 const svg=q('svg');svg.replaceChildren();q('tbody').replaceChildren();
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
 for(let g=3;g>=0;g--){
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
   const show=()=>q('#details').textContent=cells[0]+' · '+cells[1]+' KB · '+cells[2]+' DSSIM × 1,000 · '+cells[3]+' flicker';
   dot.onmouseenter=dot.onfocus=row.onmouseenter=show;
   if(k===prefix+'1')show();
 }
}
q('#metric').onchange=q('#sample').onchange=draw;draw();
</script></html>"""
args.output.write_text(page.replace('__DATA__', data))
