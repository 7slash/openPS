"""Build a concert grand using the SolidCraft command scripting interface.
Millimetres, keyboard on -Y.  Run from the openPS source root.
"""
import json,sys,math,subprocess,os
from pathlib import Path
from math import sin,cos,radians,sqrt,dist,hypot
BASE=Path('dist/cfx').absolute()
OUT=Path('target/cfx').absolute()
for p in [BASE,OUT]: p.mkdir(parents=True,exist_ok=True)
SC=os.environ.get('SOLIDCRAFT_CLI','/Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli')
stage=int(sys.argv[1]) if len(sys.argv)>1 else 6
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
def profile(n,points,plane,z,holes=()):
    a=n+'_plan'
    cmd('sketch.create',name=a,plane=plane,**({'offset':z} if z else {}))
    count=0
    for path in [points,*holes]:
        pts=[[round(x,4),round(y,4)] for x,y in path]
        assert len(set(map(tuple,pts)))==len(pts),a
        cmd('sketch.line',points=pts,closed=True,infer=False)
        count+=len(pts)
    cmd('sketch.constraint.fix',entities=['l'+str(i+1) for i in range(count)])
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
# CCW, looking down at the instrument from above the player.
edge=[(800,500),(800,811)]
curve(edge,(800,952),(666,946),(491,1097),12)
curve(edge,(266,1288),(246,1498),(198,1875),15)
curve(edge,(174,2063),(164,2235),(137,2465),10)
curve(edge,(117,2635),(-38,2750),(-245,2750),14)
edge.append((-519,2750))
curve(edge,(-698,2750),(-800,2648),(-800,2476),13)
edge.append((-800,500))
def inner(n,start=500):
    pp=offset(edge,n)
    pp[0]=(pp[0][0],start);pp[-1]=(pp[-1][0],start)
    return pp
def band(a,b,start=500):
    return inner(a,start)+inner(b,start)[::-1]
def loft_leg(n,x,y):
    sections=[]
    for z,sz in [(127,78),(514,109)]:
        t=sz/2;pts=[(x-t,y-t),(x+t,y-t),(x+t,y+t),(x-t,y+t)]
        sections.append({'sketch':profile(n+str(z),pts,'XY',z)})
    cmd('solid.loft',**add(n,'ink',3.6,'Supports'),sections=sections)
cmd('parameters.add',name='KeybedThickness',expression='45 mm')
box('Keybed','ink',-800,0,'660 mm-KeybedThickness',1600,800,'KeybedThickness',3)
slab('Bent_rim','ink',band(0,55),660,344,3.2)
slab('Walnut_liner','wood',band(55,65),664,338,1.5)
slab('Soundboard','spruce',inner(66,505),797,15,1.2,'Harp')
slab('Rear_skirt','ink',inner(1,801),633,27,3)
slab('Belly','shadow',inner(67,801),660,124,2)
cheek=[(0,660),(0,760)]
curve(cheek,(0,782),(14,783),(66,783),6)
curve(cheek,(205,783),(271,896),(222,1004),14)
cheek.extend([(500,1004),(500,660)])
for x,s in [(-800,'Bass'),(737,'Treble')]:
    slab(s+'_scroll','ink',cheek,x,63,3.4,'Cabinet','YZ')
    box(s+'_keyblock','ink',-737 if x<0 else 614,28,660,123,162,99,3.5)
box('Key_front','ink',-737,0,660,1474,28,53,2)
box('Key_shadow','shadow',-614,28,660,1228,165,48,1)
box('Fallboard','satin',-737,194,661,1474,34,277,3.2)
box('Fallboard_crown','ink',-737,181,938,1474,57,21,3.5)
box('Action_chest','ink',-736,238,660,1472,262,300,2)
box('Desk_shelf','ink',-735,239,960,1470,252,31,2.5)
box('Desk_ledge','satin',-474,250,991,948,102,14,3,'Music_desk')
desk=[(304,1005),(323,1005),(426,1243),(409,1250)]
slab('Solid_music_desk','satin',desk,-450,900,5.5,'Music_desk','YZ')
# Long straight-side hinge, front leaf folded back on the raised lid.
theta=radians(32)
hinge=[-800,0,1006]
lidplane=plane(hinge,[cos(theta),0,sin(theta)],[0,1,0])
slab('Main_lid','ink',[(x+800,y) for x,y in inner(0,516)],0,24,4,'Lid',lidplane)
flapplane=plane([-800-27*sin(theta),0,1006+27*cos(theta)],[cos(theta),0,sin(theta)],[0,1,0])
slab('Front_leaf','ink',[(0,516),(1600,516),(1600,810),(0,810)],0,22,3.4,'Lid',flapplane)
rod('Lid_stick','ink',(680,771,948),(280,820,1679),15,1,'Stay',10)
# Shouldered legs, paired wheels and lyre.
legs=[(-674,354,'Bass'),(674,354,'Treble'),(-376,2504,'Tail')]
for x,y,n in legs:
    top=615 if n!='Tail' else 633
    loft_leg(n+'_leg',x,y)
    if stage<4: box(n+'_capital','ink',x-73,y-79,526,146,158,top-548,5,'Supports')
    box(n+'_shoe','ink',x-113,y-125,top-22,226,250,22,3,'Supports')
    rod(n+'_ferrule','brass',(x,y,96),(x,y,122),43,2,'Supports')
    for side,dx in enumerate([-41,12]):
        rod(n+'_castor_'+str(side),'brass',(x+dx,y,47),(x+dx+29,y,47),47,3,'Supports')
    box(n+'_fork','brass',x-10,y-19,42,20,38,54,2,'Supports')
    rod(n+'_axle','brass',(x-12,y,47),(x-10,y,47),11,g='Supports')
    rod(n+'_bush','brass',(x+10,y,47),(x+12,y,47),11,g='Supports')
box('Lyre_head','ink',-164,262,581,328,116,34,3,'Lyre')
box('Lyre_foot','ink',-150,245,51,300,100,74,4,'Lyre')
for side,x in enumerate([-150,110]):
    box('Lyre_post_'+str(side),'ink',x,266,125,40,74,456,3,'Lyre')
    rod('Lyre_brace_'+str(side),'ink',(x+20,350,98),(x+20,722,608),6,g='Lyre')
for i,x in enumerate([-91,0,91]):
    rod('Pedal_rod_'+str(i),'brass',(x,298,125),(x,298,581),4,g='Lyre')
    rod('Pedal_'+str(i),'brass',(x,244.5,81),(x,78,73),10,g='Lyre')
if stage>=2:
    exec(Path('art/cfx/interior.py').read_text())
if stage>=4:
    exec(Path('art/cfx/details.py').read_text())
    for x,y,n in legs: capital(n+'_capital',x,y,615 if n!='Tail' else 633)
if stage>=5:
    exec(Path('art/cfx/pinblock.py').read_text())
if stage>=6:
    exec(Path('art/cfx/supports.py').read_text())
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
