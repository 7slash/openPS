"""Build a concert grand using the SolidCraft command scripting interface.
Millimetres, keyboard on -Y.  Run from the openPS source root.
"""
import json,sys,math,subprocess,os
from pathlib import Path
from math import sin,cos,radians,sqrt,dist,hypot
sys.path.insert(0,'art/cfx')
from makes import *
BASE=folder('dist/cfx2').absolute()
OUT=folder('target/cfx2').absolute()
for p in [BASE,OUT]: p.mkdir(parents=True,exist_ok=True)
SC=os.environ.get('SOLIDCRAFT_CLI','/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli')
stage=int(sys.argv[1]) if len(sys.argv)>1 else 8
commands=[]; parts={}; exclusions=[]; sketches=[]
def cmd(command,**params):
    commands.append(dict(command=command,params=params))
def add(name,mat,bevel=1.4,group='Cabinet'):
    assert name not in parts,name
    parts[name]=dict(mat=mat,bevel=bevel,group=group)
    return dict(name=name,body_name=name,operation='new')
def box(n,mat,x,y,z,w,d,h,b=1.4,g='Cabinet'):
    cmd('solid.box',**add(n,mat,b,g),corner=[x,y,z],length=w,width=d,height=h)
def rod(n,mat,a,b,r,bev=.6,g='Hardware',r2=None):
    lng=dist(a,b)
    cmd('solid.cylinder' if r2 is None else 'solid.cone',**add(n,mat,bev,g),base=a,axis=[(v-u)/lng for u,v in zip(a,b)],height=lng,radius=r,**({} if r2 is None else {'top_radius':r2}))
def profile(n,points,plane,z,holes=(),bores=()):
    a=n+'_plan'
    cmd('sketch.create',name=a,plane=plane,**({'offset':z} if z else {}))
    count=0
    for path in [points,*holes]:
        if not path:continue
        pts=[[round(x,4),round(y,4)] for x,y in path]
        assert len(set(map(tuple,pts)))==len(pts),a
        cmd('sketch.line',points=pts,closed=True,infer=False)
        count+=len(pts)
    for x,y,r in bores:
        cmd('sketch.circle.center',center=[x,y],radius=r)
    cmd('sketch.constraint.fix',entities=(['l'+str(i+1) for i in range(count)]+
                                         ['c'+str(i+1) for i in range(len(bores))]))
    sketches.append((a,len(commands)))
    cmd('sketch.solve')
    cmd('sketch.finish')
    return a
def slab(n,mat,pts,z,h,b=1.6,g='Cabinet',plane='XY',holes=()):
    a=profile(n,pts,plane,z,holes)
    cmd('solid.extrude',**add(n,mat,b,g),sketch=a,distance=h)
def plane(o,x,y):
    return dict(origin=o,x_dir=x,y_dir=y)
def curve(pts,c1,c2,end,k=8):
    a=pts[-1]
    for i in range(1,k+1):
        t=i/k;u=1-t
        pts.append(tuple(u**3*x+3*u*u*t*y+3*u*t*t*z+t**3*w for x,y,z,w in zip(a,c1,c2,end)))
def offset(path,t):
    out=[]
    for i,(x,y) in enumerate(path):
        v=path[max(0,i-1)]; w=path[min(len(path)-1,i+1)]
        dx=w[0]-v[0];dy=w[1]-v[1];l=hypot(dx,dy)
        out.append((x-dy/l*t,y+dx/l*t))
    return out
def include(name):
    program=Path('art/cfx',name+'.py')
    exec(compile(program.read_text(),str(program),'exec'),globals())
include('drawing')
edge=traced_edge()
def inner(n,start=236):
    pp=offset(edge,n)
    pp[0]=(pp[0][0],start);pp[-1]=(pp[-1][0],start)
    return pp
def band(a,b,start=236):
    return inner(a,start)+inner(b,start)[::-1]
def loft_leg(n,x,y):
    sections=[]
    for z,sz in [(127,78),(514,109)]:
        t=sz/2;pts=[(x-t,y-t),(x+t,y-t),(x+t,y+t),(x-t,y+t)]
        sections.append({'sketch':profile(n+str(z),pts,'XY',z)})
    cmd('solid.loft',**add(n,'ink',3.6,'Supports'),sections=sections)
include('action')
slab('Bent_rim','ink',band(0,51),660,344,3.2)
slab('Walnut_liner','wood',band(51,62),665,338,1.5)
slab('Soundboard','spruce',inner(63,238),795,17,1.2,'Harp')
slab('Rear_skirt','ink',inner(1,801),633,27,3)
slab('Belly','shadow',inner(67,801),660,124,2)
# Long straight-side hinge, front leaf folded back on the raised lid.
theta=radians(32)
hinge=[-800,0,1006]
lidplane=plane(hinge,[cos(theta),0,sin(theta)],[0,1,0])
slab('Main_lid','ink',[(x+800,y) for x,y in inner(0,610)],0,24,4,'Lid',lidplane)
flapplane=plane([-800-27*sin(theta),0,1006+27*cos(theta)],[cos(theta),0,sin(theta)],[0,1,0])
slab('Front_leaf','ink',[(0,610),(1600,610),(1600,998),(0,998)],0,22,3.4,'Lid',flapplane)
rod('Lid_stick','ink',(680,771,948),(280,820,1679),15,1,'Stay',10)
# Shouldered legs, paired wheels and lyre.
legs=[(-653,354,'Bass'),(653,354,'Treble'),(-376,2504,'Tail')]
for x,y,n in legs:
    top=615 if n!='Tail' else 633
    loft_leg(n+'_leg',x,y)
    box(n+'_shoe','ink',x-113,y-125,top-22,226,250,22,3,'Supports')
    rod(n+'_ferrule','brass',(x,y,96),(x,y,122),43,2,'Supports')
    for side,dx in enumerate([-41,12]):
        rod(n+'_castor_'+str(side),'brass',(x+dx,y,47),(x+dx+29,y,47),47,3,'Supports')
    box(n+'_fork','brass',x-10,y-19,42,20,38,54,2,'Supports')
    rod(n+'_axle','brass',(x-12,y,47),(x-10,y,47),11,g='Supports')
    rod(n+'_bush','brass',(x+10,y,47),(x+12,y,47),11,g='Supports')
include('lyre')
(OUT/'layout.json').write_text(json.dumps(dict(keys=keys,legs=legs,desk=desk,stops=pedal_stations)))
include('details')
include('supports')
if stage>=7:include('interior')
colors=dict(ink='#1c1e24',satin='#292b2d',brass='#d6a258',shadow='#0c0c0c',wood='#742e1d',spruce='#d69555',ivory='#fcf5e4',felt='#9b1123',plate='#d88737',steel='#aeb2c0',ebony='#16151a',copper='#a5532c',nickel='#a39a87')
for m,c in colors.items():
    names=[n for n,v in parts.items() if v['mat']==m]
    if names:cmd('appearance.assign',bodies=names,color=c)
cmd('file.export',path=str(OUT/('piano'+str(stage)+'.obj')),format='obj',bodies=[k for k in parts if not k.startswith(('Wire_','Pin_0','Pin_1'))],chord=.16,overwrite=True)
cmd('inspect.interference',budget_s=60,**({'exclude_pairs':exclusions} if exclusions else {}))
cmd('inspect.measure')
out='piano'+str(stage)
(OUT/(out+'.json')).write_text(json.dumps(dict(commands=commands)))
(OUT/(out+'.parts')).write_text(json.dumps(dict(parts=parts,sketches=sketches,edge=edge)))
print('SolidCraft',len(commands),'steps',len(parts),'bodies',flush=True)
