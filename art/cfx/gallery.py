"""Make an offline review gallery. The portable version uses relative PNG paths."""
from html import escape
from pathlib import Path
out=Path('dist/cfx')
views=[
 ('recital-concert','Concert light'),('hero','Three-quarter'),('high','Over the rim'),
 ('player','Player'),('side','Treble side'),('back','Tail and hinges'),('cover','Closed lid'),
 ('detail','Solid desk'),('recital-keys','Along the keys'),('touch','Key fronts'),
 ('harp','Plate plan'),('strings','Overstrings'),('lyre','Pedal lyre'),('castor','Double caster'),
 ('profile','Waist'),('recital-nocturne','Evening'),('underframe','Underside')]
def gallery(items,inline):
    stage=[];tabs=[]
    for i,(name,caption) in enumerate(items):
        source=out/(name+'.png')
        assert source.is_file(),source
        src=str(source.absolute()) if inline else source.name
        stage.append('<img '+('hidden ' if i else '')+'src="'+escape(src)+'" alt="'+caption+'">')
        tabs.append(f'<button aria-pressed="{str(i==0).lower()}">{caption}</button>')
    return '''<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Concert grand · openPS</title><style>
*{box-sizing:border-box}body{margin:0 auto;width:100%;max-width:1180px;font:14px var(--font-sans,system-ui);color:var(--foreground,inherit)}
figure{padding:0;margin:0}img{display:block;width:100%;height:auto;border-radius:var(--radius,10px);cursor:zoom-in}
img[hidden]{display:none}.limited{max-height:840px;object-fit:contain}.expanded{max-height:none;cursor:zoom-out}
nav,footer{display:flex;align-items:center;flex-wrap:wrap;gap:6px}footer{padding:12px 0;gap:9px}
button{font:inherit;color:inherit;cursor:pointer;border:1px solid var(--border,#aaaaaa77);border-radius:9px;padding:7px 11px;background:transparent}
button[aria-pressed=true]{background:var(--foreground,#262524);color:var(--background,#fff);border-color:transparent}
footer strong{margin-right:auto}output{font-variant-numeric:tabular-nums;color:var(--muted-foreground,inherit)}
button:focus-visible{outline:2px solid var(--ring,#ac7a46)}
@media(max-width:490px){button{font-size:12px;padding:6px 8px}footer{font-size:13px}}
</style><body><main><figure>'''+''.join(stage)+'''</figure>
<footer><output></output><strong aria-live="polite"></strong><button id="prev" aria-label="Previous angle">←</button>
<button id="next" aria-label="Next angle">→</button></footer>
<nav aria-label="Camera angles">'''+''.join(tabs)+'''</nav></main>
<script>
const pics=[...document.querySelectorAll('img')], tabs=[...document.querySelectorAll('nav button')];
let current=0;
function selectView(i){
 current=(i+pics.length)%pics.length;
 pics.forEach((pic,k)=>{pic.hidden=k!==current;tabs[k].setAttribute('aria-pressed',String(k===current))});
 document.querySelector('strong').textContent=pics[current].alt;
 document.querySelector('output').textContent=String(current+1).padStart(2,'0')+' / '+pics.length;
}
tabs.forEach((button,i)=>button.onclick=()=>selectView(i));
document.querySelector('#prev').onclick=()=>selectView(current-1);
document.querySelector('#next').onclick=()=>selectView(current+1);
document.addEventListener('keydown',e=>{if(e.key==='ArrowLeft')selectView(current-1);if(e.key==='ArrowRight')selectView(current+1)});
pics.forEach(pic=>{pic.className='''+("'expanded'" if inline else "'limited'")+''';pic.onclick=()=>{if(pic.className==='limited')pic.className='expanded';else '''+('selectView(current+1)' if inline else "pic.className='limited'")+'''}});
selectView(0);
</script></body></html>'''
items=[v for v in views if (out/(v[0]+'.png')).is_file()]
(out/'Gallery.html').write_text(gallery(items,False))
Path('target/cfx/inline.html').write_text(gallery([v for v in items if v[0] in {'recital-concert','high','side','detail','back','lyre'}],True))
print(len(items),'angles')
