"""Write the two self-contained SVGs from the stage 8 plan. No render needed."""
import json
from math import sin, exp
from pathlib import Path
from xml.sax.saxutils import escape

root = Path(__file__).resolve().parents[2]
work = root / 'target/cfx2'
layout, scale, parts = [json.loads((work / f).read_text())
                        for f in ('layout.json', 'strings.json', 'piano8.parts')]
gold, mint, white = '#ffcc85', '#73f0de', '#fff6e5'
out = []
add = out.append


def line(d, color, width=1, opacity=1, fill='none', extra=''):
    add(f'<path d="{d}" fill="{fill}" stroke="{color}" stroke-width="{width}" opacity="{opacity}" {extra}/>')


def points(coords):
    return 'M' + ' '.join(f'{x:.1f},{y:.1f}' for x, y, *_ in coords)


def dot(x, y, r, fill, stroke='none', width=1):
    add(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>')


def label(x, y, s, size, color=white, weight=400, track=0, face='Arial,Helvetica,sans-serif', align='start'):
    add(f'<text x="{x}" y="{y}" font-family="{face}" font-size="{size}" font-weight="{weight}" letter-spacing="{track}" fill="{color}" text-anchor="{align}">{escape(s)}</text>')


def piano():
    add('<g id="instrument" stroke-linejoin="round">')
    edge = points(parts['edge']) + 'L-800 5H800Z'
    for w, c in [(24,'#030a11'), (14,'#a4bbb9'),(10,'#24343d'),(4,'#617783')]:
        line(edge,c,w,fill='#09111b')
    add('<g transform="translate(0 41) scale(.951 .973)">')
    line(points(parts['edge'])+'Z','#ffcd8b',6,fill='url(#board)')
    add('</g>')
    # Spruce grain and rib lines stop at the case.
    add('<g clip-path="url(#wood)">')
    for j in range(-1800, 2900, 18):
        line(f'M-800 {j}l1600 1140','#edc784',1.5,.14)
    for j in range(720, 4020, 205):
        line(f'M-800 {j}l1600 -1900','#df9d5c',9,.15)
    add('</g>')
    for loop in ('field','bell'):
        line(points(layout[loop])+'Z','#e5a965',5,fill='url(#bronze)')
    line(points(layout['apron']),gold,4,.75)
    for x,y,r in layout['ports']+[layout['cup']]:
        dot(x,y,r+12,'#7f4827','#d29959',3)
        dot(x,y,r+5,'url(#metal)','#ffdb94',2)
        dot(x,y,r-4,'#10161b','#431d0b',4)
        dot(x,y,r-11,'none','#9d6b42',2)
    runs = scale['runs']
    for group in (runs[:8],runs[8:22],runs[22:]):
        bridge = points([p for _,p,_ in group])
        for w,c in [(53,'#27141a'),(40,'#d7784f'),(28,'#321d1b'),(8,'#e9a65c')]:
            line(bridge,c,w)
    for group in (runs[:22],runs[22:]):
        line(points([(x,y-74) for (x,y,_),_,_ in group]),'#f15537',32)
    # Draw the actual courses, including the copper bass crossing the plain wire.
    assert len(scale['wires']) == len(scale['pins']) == 243
    for (_, a, b, _, k), pin in reversed(list(zip(scale['wires'],scale['pins']))):
        bright = k in (12,19,24,28,31,36,40,43)
        d = points([pin,a,b])
        if bright:
            line(d,mint,12,.16)
        line(d,mint if bright else ('#ffac63' if k<22 else '#f5e1bf'),
             4 if bright else (3.7 if k<22 else 1.75),1 if bright else .79)
        dot(*pin[:2],5.1,'#ffe6b2','#181522',2)
        dot(*b[:2],3.8,'#ffe6b2')
    for x,y,_,s,w,h in layout['damper_heads']:
        d=points([(x-s*h,y-h),(x+s*h,y+h)])
        line(d,'#0a0d13',w*2.15)
        line(d,'#546065',2)
    web=''.join(points(p)+'Z' for p in layout['web'])
    line(web,'#341e15',10,fill='#653820',extra='fill-rule="evenodd"')
    line(web,'#ffe7ae',3,fill='url(#metal)',extra='fill-rule="evenodd"')
    for x,y in parts['edge'][3:-3:6]:
        dot(.927*x, .954*y+56, 7, '#312419', gold, 2)
    for x,y in layout['seats']:
        dot((x-294)*2.91,(990-y)*2.81,11,'#120e11',gold,4)
    # 52 naturals, then the 36 raised keys.
    line('M-748 212H748','#927353',3)
    line('M-620 161H620','#fe593c',12)
    for black in (False,True):
        for midi,x in layout['keys']:
            if (midi%12 in (1,3,6,8,10))!=black:
                continue
            w=12 if black else 22.4
            y=68 if black else 15
            fill=mint if midi-21 in (12,19,24,28,31,36,40,43) else ('#0b1016' if black else 'url(#ivory)')
            line(f'M{x-w/2:.1f} {y}h{w}V156h-{w}Z','#11151a',1.4,fill=fill)
    for side in (-1,1):
        line(f'M{side*644} 24V168H{side*774}V24Z','#455a63',3,fill='#101924')
    for x in (-48,0,48):
        line(f'M{x-7} 0l-5 -54q12 -12 24 0l-5 54Z',gold,2,fill='url(#metal)')
    add('</g>')


# The coordinates refer to the plan, in millimetres.
notes=[
 ('Strings',(-456,2120),['A single string can vibrate','in up to 192 bending modes,','each with its own decay.']),
 ('Soundboard',(-691,1510),['Spruce flexes differently','along and across the grain.','Ribs shape local resonances.']),
 ('Dampers',(-539,610),['Felt meets each wire as the','key rises. The highest 20 keys','ring freely after release.']),
 ('Key action',(-432,92),['Wooden keys flex. A catch','stops the hammer bouncing','back for a second strike.']),
 ('Air & lid',(182,2240),['Eight air resonances shift','as the lid opens. Listen from','the keys, strings or hall.']),
 ('Bridges', (-41,1229),['Vibrations travel through','two bridges, waking strings','the hammers never struck.']),
 ('Hammers',(354,535),['The shank flexes. A harder','strike compresses more felt','against the strings.']),
 ('Pedals',(48,-45),['Three spring-loaded linkages','model the pedals, down to','a half-lift of the dampers.']),
]

def poster(narrow):
    out.clear()
    width,height = (740,2390) if narrow else (1440,1330)
    cx=width//2
    base=1080 if narrow else 1052
    zoom=.303
    add(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-labelledby="title summary">')
    add('<title id="title">Anatomy of openPS</title><desc id="summary">An overhead cutaway of a physically modeled concert grand. Eight callouts trace the action, hammers, wires, dampers, pedals, bridges, soundboard and air. The piano generates audio without recordings.</desc>')
    add('''<defs>
<radialGradient id="bg"><stop stop-color="#14323a"/><stop offset="1" stop-color="#080f17"/></radialGradient>
<linearGradient id="board" x2=".8" y2="1"><stop stop-color="#77502e"/><stop offset=".56" stop-color="#38271f"/><stop offset="1" stop-color="#a46838"/></linearGradient>
<linearGradient id="metal" x2="1" y2=".24"><stop stop-color="#b4672c"/><stop offset=".19" stop-color="#ffe4a6"/><stop offset=".33" stop-color="#be7436"/><stop offset=".69" stop-color="#ffda89"/><stop offset="1" stop-color="#b06128"/></linearGradient>
<linearGradient id="bronze" x2=".8" y2="1"><stop stop-color="#56291a"/><stop offset=".5" stop-color="#ac5d2a"/><stop offset="1" stop-color="#462416"/></linearGradient>
<linearGradient id="ivory" x2="0" y2="1"><stop stop-color="#fff8e7"/><stop offset="1" stop-color="#baa990"/></linearGradient>
<pattern id="grid" width="32" height="32" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r="1" fill="#8ec8d4" opacity=".18"/></pattern>''')
    add(f'<clipPath id="wood"><path transform="translate(0 41) scale(.95 .97)" d="{points(parts["edge"])}Z"/></clipPath></defs>')
    add('<rect width="100%" height="100%" fill="url(#bg)"/><rect width="100%" height="100%" fill="url(#grid)"/>')
    pad=36 if narrow else 64
    # Signature and a stylized free decay.
    for i,h in enumerate([21,32,27,20,16,12,8]):
        line(f'M{pad+i*5} 74v-{h}',gold,3)
    label(pad+47,73,'PHYSICAL MODELING',18,gold,700,3)
    label(pad,157,'Anatomy of openPS',69 if narrow else 82,white,400,-2,'Georgia,Times New Roman,serif')
    if not narrow:
        for j in range(16):
            wave=[]
            for x in range(0,517,3):
                t=x/516
                amp=73*(1-exp(-t*22))*exp(-t*2.8)*(1-t**4)
                y=108+amp*(sin(42*t+j*.09)+.32*sin(78*t+j*.24))
                wave.append((858+x,y))
            line(points(wave),mint,1.3,.51)
    line(f'M{pad} 191H{width-pad}','#46616b')
    # Contours are illustrative, not acoustic measurements.
    for j in range(34):
        f=j/33
        x=cx+42+f*48
        y=base-539
        w=147+f*144
        h=137+f*218
        d=f'M{x} {y-h}c{w*.7} 0 {w*.68} {h*.53} {w} {h}C{x+1.38*w} {y+h*.60} {x+w*.27} {y+h*1.14} {x-w*.31} {y+h*.74}S{x-w*1.18} {y-h} {x} {y-h}Z'
        line(d,mint,1.25,round(.48*(1-f)**1.3,3))
    add(f'<g transform="translate({cx} {base}) scale({zoom} -{zoom})">')
    piano()
    add('</g>')
    for i,(title,(a,b),copy) in enumerate(notes):
        left=i<4
        x=pad if left else (383 if narrow else 1036)
        y=(1195+238*(i%4)) if narrow else 307+219*(i%4)
        tx,ty=cx+a*zoom,base-b*zoom
        number=f'{i+1:02}'
        if narrow:
            dot(tx,ty,23,'#08161f',mint,2)
            label(tx,ty+8,number,23,mint,700,align='middle')
        else:
            u=x+46 if left else x-12
            v=437 if left else 993
            end=tx+(-28 if left else 28)
            line(f'M{u} {y-48}H{v}L{end} {ty}H{tx}',mint,1.6,.73)
            dot(tx,ty,10,'#0c1920',mint,2)
            dot(tx,ty,4,mint)
        label(x,y-41,number,21,mint,700,2)
        label(x,y,title,34,white,700,-.7)
        for j,s in enumerate(copy):
            label(x,y+39+32*j,s,23 if narrow else 22,'#c7d4d8')
    top=2104 if narrow else 1124
    line(f'M{pad} {top}H{width-pad}','#46616b')
    for i,(n,unit) in enumerate([('88','PLAYABLE KEYS'),('243','INDIVIDUAL STRINGS'),('48,000','STEPS PER SECOND'),('0','RECORDED SAMPLES')]):
        col,row=(i%2,i//2) if narrow else (i,0)
        step=(width-pad*2)//(2 if narrow else 4)
        x=pad+step*(col+.5)
        y=top+row*130
        if col:line(f'M{pad+step*col} {y+35}v{82 if narrow else 112}','#3b5360')
        label(x,y+(74 if narrow else 100),n,58 if narrow else 72,gold,400,-1,'Georgia,Times New Roman,serif','middle')
        label(x,y+(108 if narrow else 146),unit,18,white,700,1.7,align='middle')
    add('</svg>')
    filename='inside-openps'+('-mobile' if narrow else '')+'.svg'
    (root/'docs'/filename).write_text('\n'.join(out)+'\n')


if __name__=='__main__':
    for narrow in (False,True):
        poster(narrow)
