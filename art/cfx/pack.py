"""Pack the surfaces of live.py for the application:

    MAKE=x python3 art/cfx/pack.py [side front action]

Writes models/<make>-<view>.scene. src/live/scene.rs reads it. All numbers are
little endian.
"""
import json,os,struct,sys
import numpy as np
from pathlib import Path
root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'art/cfx'))
from makes import MAKE,name as make,folder
from thin import thinned
work=folder(root/'target/cfx2');dest=root/'models';dest.mkdir(exist_ok=True)
looks=MAKE['looks']
# Dark and light of the grain, and its stretch per metre. As in studio.py.
GRAIN={
    'wood':(*looks.get('rim',((.021,.003,.0008),(.15,.029,.007))),(4,3,137)),
    'spruce':(*looks.get('spruce',((.465,.253,.098),(.846,.590,.320))),(740,4,4)),
    'key front':((.579,.528,.43),(.717,.682,.592),(8,7,1450)),
    'ebony pore':((.00087,.00065,.00052),(.0084,.0072,.0067),(2140,38,1960)),
    'maple':((.24,.10,.042),(.36,.175,.082),(90,6,90)),
    'key wood':((.30,.145,.065),(.43,.235,.118),(420,3,60)),
    'rail wood':((.42,.215,.09),(.54,.30,.14),(4,90,90)),
    'beech':((.17,.075,.036),(.26,.125,.063),(5,160,160)),
}
METAL='steel copper aluminium brass nickel bronze bracket graphite'.split()+['fine brass','plated pin']
MIRROR=['ink','fallboard','trim']

def varints(v):
    """Differences of the indices, small ones in one byte."""
    d=np.diff(v.astype(np.int64),prepend=0);z=np.where(d<0,-2*d-1,2*d).astype(np.uint32)
    out=np.zeros((len(z),5),np.uint8);used=np.zeros((len(z),5),bool);rest=z.copy()
    for k in range(5):
        used[:,k]=(rest>0)|(k==0)
        out[:,k]=rest&127;rest=rest>>7
        out[:,k]|=((rest>0)*128).astype(np.uint8)
    return out[used].tobytes()

def spread(v):
    v=v.astype(np.uint64)
    for s,m in ((32,0x1f00000000ffff),(16,0x1f0000ff0000ff),(8,0x100f00f00f00f00f),(4,0x10c30c30c30c30c3),(2,0x1249249249249249)):
        v=(v|(v<<np.uint64(s)))&np.uint64(m)
    return v

def welded(pos,normal,tag,light,fine,metal=()):
    """Corners become vertices. Their light is a mean of all triangles there,
    which also takes most of the noise away."""
    n=len(pos)
    q=np.zeros(3*n,[('p','<u2',3),('t','<u2'),('n','<i2',3)])
    q['p']=pos.reshape(-1,3);q['t']=np.repeat(tag,3)
    q['n']=np.round(normal.reshape(-1,3)*(32000 if fine else 12))
    raw=q.view('V14')
    _,first,back=np.unique(raw,return_index=True,return_inverse=True)
    back=back.reshape(-1)
    tri=back.reshape(-1,3)
    tri=tri[(tri[:,0]!=tri[:,1])&(tri[:,1]!=tri[:,2])&(tri[:,2]!=tri[:,0])]
    # Neighbours in space follow each other, moving parts in one piece.
    c=pos.reshape(-1,3)[first][tri].astype(np.uint32).mean(1).astype(np.uint32)>>4
    code=spread(c[:,0])|spread(c[:,1])<<np.uint64(1)|spread(c[:,2])<<np.uint64(2)
    tri=tri[np.argsort(code,kind='stable')]
    flat=tri.ravel();_,seen,to=np.unique(flat,return_index=True,return_inverse=True)
    rank=np.empty(len(seen),np.int64);rank[np.argsort(seen)]=np.arange(len(seen))
    index=rank[to.reshape(-1)];source=flat[np.sort(seen)]
    # A corner can end up inside a touching part, which leaves it black, or
    # catch a rare bright path. Neither counts for much.
    rest=light.reshape(len(back),-1)[:,3:];x=light.reshape(len(back),-1)[:,:3].astype(float);bright=x.mean(1)+1e-7;n=len(first)
    total=lambda w,v:np.bincount(back,w*v,n)
    middle=total(1.,bright)/np.bincount(back,minlength=n)
    for _ in range(3):
        r=bright/middle[back];w=(r/(r+.4))**2/np.maximum(1,r/2)
        middle=total(w,bright)/total(w,1.)
    mean=np.stack([total(w,x[:,k]) for k in range(3)],1)/total(w,1.)[:,None]
    loose=np.isin(q['t'][first]//512,metal)
    mean=calmed(mean,q['n'][first],tri)
    if loose.any():
        e=loose[tri].all(1);mean=calmed(calmed(mean,q['n'][first],tri[e],4.),q['n'][first],tri[e],2.)
    if fine:mean=np.concatenate([mean,(total(1.,rest[:,0])/np.bincount(back,minlength=n))[:,None]],1)
    return q[first][source],mean[source],index

def packed(c):
    c=np.round(np.cbrt(np.clip(c/8,0,1))*1023).astype(np.uint32);return c[:,0]|c[:,1]<<10|c[:,2]<<20

def calmed(c,normal,tri,loose=1.):
    """Take the rest of the noise away, but keep the edges of the shadows.
    Reflections in metal are loose: they get more of it."""
    n=normal/np.linalg.norm(normal+1e-6,axis=1,keepdims=True)
    e=np.concatenate([tri[:,[0,1]],tri[:,[1,2]],tri[:,[2,0]]]);e=np.unique(np.sort(e,1),axis=0)
    flat=(n[e[:,0]]*n[e[:,1]]).sum(1);e=e[flat>.9]
    a,b=np.concatenate([e,e[:,::-1]]).T
    # A corner that is far darker or brighter than all around it is a speck.
    for _ in range(3):
        level=np.log(c.mean(1)+1e-5);count=np.bincount(a,minlength=len(c))
        low=np.full(len(c),99.);np.minimum.at(low,a,level[b])
        high=np.full(len(c),-99.);np.maximum.at(high,a,level[b])
        middle=np.bincount(a,level[b],len(c))/np.maximum(count,1)
        speck=(count>2)&((level<low-.7)|(level>high+.7)|(level<middle-1.6))
        mean=np.stack([np.bincount(a,np.log(c[b,k]+1e-5),len(c)) for k in range(3)],1)/np.maximum(count,1)[:,None]
        c=np.where(speck[:,None],np.exp(mean),c)
    for width in (.8,.6,.45,.35):
        level=np.log(c.mean(1)+1e-4)
        w=np.exp(-.5*((level[a]-level[b])/width/loose)**2)
        whole=1+np.bincount(a,w,len(c))
        c=(c+np.stack([np.bincount(a,w*c[b,k],len(c)) for k in range(3)],1))/whole[:,None]
    return c

def pack(view):
    tag=os.getenv('TAG','')
    d=np.load(work/(tag+view+'.npz'));j=json.loads((work/(tag+view+'.json')).read_text())
    names=j['names'];tri,normal,mat,part,light,free=[d[k] for k in ('tri','normal','mat','part','light','free')]
    kinds=np.array([MIRROR.index(n) if n in MIRROR else 3+list(GRAIN).index(n) if n in GRAIN else 62 if n in METAL else 63 for n in names])
    # The finished pictures of the CFX were graded warmer than the bare shaders.
    grade=np.ones((len(names),3))
    for i,n in enumerate(names):
        if n in ('plate','gold edge','cast shade','bronze'):grade[i]=1.,.86,.55
        elif n=='spruce':grade[i]=np.array((.95,.86,.70))*(.68 if view=='action' else 1)
        elif n=='wood':grade[i]=(.72,.62,.5) if view=='action' else (1,.95,.9)
        elif view=='action' and n not in MIRROR:grade[i]=.86,.82,.77
    light=light*grade[mat][:,None]
    if make=='bosendorfer' and view=='front':
        # The longer lid looks past the end of the card that the others reflect.
        for lights in j['lights']:
            for l in lights:
                if l['name']!='Soft end':continue
                more=.5;end=[q for q in l['stops'] if q[1]>1][-1]
                l['at']=[a+more*b for a,b in zip(l['at'],l['u'])];l['u']=[(1+more)*b for b in l['u']]
                l['stops']=[(q[0]/(1+more),q[1]) for q in l['stops'] if q[0]<=end[0]]+[(.97,end[1]),(.98,.05),(1.,0.)]
        # Its curved edge would catch a broken strip of the window.
        n=normal[:,0];rim=(part==1)&(n@(.848,0,.530)>.8)&(np.abs(n[:,1])<.3)&(tri[:,:,1].mean(1)>1.2)
        mat=mat.copy();mat[rim]=names.index('ebony');light[rim]=.004
    # The application mirrors the keys in the fallboard. What the corners caught
    # of them would show as blots beside the sharp picture.
    if view!='action' and 'fallboard' in names:
        board=mat==names.index('fallboard')
        light[board]=np.minimum(light[board],1.5*np.median(light[board],(0,1)))
    f=lambda *v:struct.pack('<%df'%len(v),*v)
    u=lambda *v:struct.pack('<%dI'%len(v),*v)
    out=bytearray(b'OPG1')
    out+=f(*np.array(j['eye']).ravel(),j['ratio'],*j['at'],*j['pivot'],*np.ravel(j['stay']),*np.ravel(j['lid_end']))
    out+=u(len(j['lights']))
    for lights in j['lights']:
        out+=u(len(lights))
        for l in lights:
            stops=(l['stops']+[l['stops'][-1]]*8)[:8];assert len(l['stops'])<=8
            out+=f(*l['at'],*l['u'],*l['v'],float(l['two']),*l['tint'],*[s[0] for s in stops],*[s[1] for s in stops])
    out+=u(len(GRAIN))
    for a,b,stretch in GRAIN.values():
        a,b=np.array(a),np.array(b);out+=f(*(2*a/(a+b)),*(2*b/(a+b)),*stretch)
    out+=u(len(j['legs']))+f(*[c*.001 for leg in j['legs'] for c in leg[:2]])
    out+=u(j['first'],len(j['keys']))+f(*[x*.001 for _,x in j['keys']])
    out+=u(len(j.get('axles',[])))+f(*np.ravel(j.get('axles',[])))
    spans=[(k,a,b,r) for k,ps in j.get('wires',[]) for a,b,r in ps]
    out+=u(len(spans))
    for k,a,b,r in spans:out+=u(k)+f(*a,*b,r)
    tri=thinned(tri,part,np.array(j['eye']),((part>0)&(part<8))|(part>=400)|(kinds[mat]<3),.8)
    lo,hi=tri.min((0,1)),tri.max((0,1));out+=f(*lo,*hi)
    pos=np.round((tri-lo)/(hi-lo)*65535).astype(np.uint16)
    tag=(kinds[mat]*512+part).astype(np.uint16)
    shiny=kinds[mat]<3
    q,c,index=welded(pos[~shiny],normal[~shiny],tag[~shiny],light[~shiny],False,(62,))
    v=np.zeros(len(q),[('p','<u2',3),('t','<u2'),('c','<u4')]);v['p']=q['p'];v['t']=q['t']
    v['c']=packed(c)
    code=varints(index)
    out+=u(len(v),len(index),len(code))+v.tobytes()+code
    a=len(v),len(index)//3
    q,c,index=welded(pos[shiny],normal[shiny],tag[shiny],np.concatenate([light[shiny],free[shiny][...,None]],-1),True)
    v=np.zeros(len(q),[('p','<u2',3),('t','<u2'),('n','<i2',4),('c','<u4')]);v['p']=q['p'];v['t']=q['t'];v['n'][:,:3]=q['n'];v['n'][:,3]=np.round(c[:,3]*32000);v['c']=packed(c)
    code=varints(index)
    out+=u(len(v),len(index),len(code))+v.tobytes()+code
    (dest/f'{make}-{view}.scene').write_bytes(out)
    print(make,view,'vertices',a[0],'triangles',a[1],'mirrors',len(index)//3,round(len(out)/1e6,1),'MB',flush=True)

(dest/'tone.lut').write_bytes((root/'target/cfx2/tone.lut').read_bytes())
for view in sys.argv[1:] or ('side','front','action'):pack(view)
