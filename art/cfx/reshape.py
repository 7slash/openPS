"""Give the finished surfaces the dimensions of the piano in makes.py.

Everything up to here is built on the survey of one concert grand. This moves
each vertex in plan. Round and small parts keep their shape and only change
their place. Wires stay straight between their moved ends, and keep their
thickness. The keys already stand where they belong.
"""
import numpy as np
from makes import warp,across,along,WIDER

def reshape():
    fixed=('Studio','Cameras','Reflection cards','Lyre','Lyre details')
    legs=[V((x,y,0)) for x,y,_ in layout['legs']]
    def moved(p):return np.array([warp(x,y) for x,y in p])
    # The lid is flat before it opens. Its hinge moves out with the side.
    ca,sa=cos(radians(32)),sin(radians(32))
    def lid(p,leaf):
        u=(p[:,0]+800)*ca+(p[:,2]-1006)*sa;h=-(p[:,0]+800)*sa+(p[:,2]-1006)*ca
        # The front leaf lies folded back on the lid.
        q=np.array([(x+800+WIDER,y) if leaf else (lambda a:(a[0]+800+WIDER,a[1]))(warp(x-800,y)) for x,y in zip(u,p[:,1])])
        if leaf:q[:,0]=u*(800+WIDER)/800
        return np.stack([-800-WIDER+q[:,0]*ca-h*sa,q[:,1],1006+q[:,0]*sa+h*ca],1)
    # The upper end of the stick stays at its cup in the lid.
    foot=np.array((WIDER,0,0));cup=np.array(((1272*ca)*WIDER/800-WIDER,0,1272*sa*WIDER/800))
    chords={}
    for i,(a,b,_) in enumerate(runs):
        chords[i]=[np.array((*warp(q[0],q[1]),q[2])) for q in (a,b)]
    heads={}
    for i,h in enumerate(layout['damper_heads']):
        a,b=chords[i];s=(b[0]-a[0])/(b[1]-a[1])
        heads[i]=(h[0],h[1],h[3],a[0]+s*(along(h[1])-a[1]),along(h[1]),s)
    for o in list(S.objects):
        g=o.users_collection[0].name if o.users_collection else ''
        if o.type!='MESH' or g in fixed or o.name.startswith(('Natural_','Sharp_','Lip_')):continue
        data=o.data;n=len(data.vertices)
        if not n:continue
        p=np.empty(3*n,np.float32);data.vertices.foreach_get('co',p)
        p=p.reshape(-1,3).astype(float)*1000
        if g in ('Supports','Leg details','Casters'):
            for l in legs:
                near=np.hypot(p[:,0]-l.x,p[:,1]-l.y)<260
                x,y=warp(l.x,l.y);p[near]+=(x-l.x,y-l.y,0)
        elif g in ('Lid','Lid trim'):p=lid(p,o.name=='Front_leaf' or o.name.startswith('Lid_barrel'))
        elif g=='Stay':
            t=np.clip((p[:,2:]-960)/(1679-960),0,1);p+=foot*(1-t)+cup*t
        elif g=='Dampers':
            x,y,s,x1,y1,s1=heads[int(o.name[7:10])-FIRST]
            p[:,0]+=x1-x+(s1-s)*(p[:,1]-y);p[:,1]+=y1-y
        else:
            # Connected pieces, each with its lowest vertex as the label.
            e=np.empty(2*len(data.edges),np.int32);data.edges.foreach_get('vertices',e)
            a,b=e.reshape(-1,2).T
            label=np.arange(n)
            while True:
                low=label.copy();np.minimum.at(low,a,label[b]);np.minimum.at(low,b,label[a])
                low=low[low]
                if (low==label).all():break
                label=low
            _,part=np.unique(label,return_inverse=True)
            order=np.argsort(part,kind='stable');ends=np.flatnonzero(np.diff(part[order]))+1
            for idx in np.split(order,ends):
                q=p[idx];c=(q.min(0)+q.max(0))/2;size=q.max(0)-q.min(0)
                if size[:2].max()<72 and g!='Fall trim':
                    p[idx,:2]+=moved([c[:2]])[0]-c[:2];continue
                axis=None
                if g in ('Bass strings','Plain wire','Hitch tails','Tuning pins','Stay'):
                    # Along the wire: from the middle of one end to the other.
                    w=q-q.mean(0);_,_,vt=np.linalg.svd(w,full_matrices=False);axis=vt[0]
                    t=w@axis;centre=q.mean(0)+np.outer(t,axis)
                    lo,hi=centre[t.argmin()],centre[t.argmax()]
                    f=((t-t.min())/(t.max()-t.min()))[:,None]
                    da,db=[np.append(moved([k[:2]])[0]-k[:2],0) for k in (lo,hi)]
                    p[idx]+=da*(1-f)+db*f
                else:p[idx,:2]=moved(q[:,:2])
        data.vertices.foreach_set('co',(p*.001).astype(np.float32).ravel());data.update()
    # What the views, the outlines and the overlays read later.
    for i,(a,b,_) in enumerate(runs):a[:],b[:]=map(list,map(lambda q:[float(v) for v in q],chords[i]))
    for w in scale['wires']:
        for q in (w[1],w[2]):q[0],q[1]=warp(q[0],q[1])
    for i,h in enumerate(layout['damper_heads']):h[0],h[1],h[3]=map(float,heads[i][3:])
    layout['legs']=[(*warp(x,y),n) for x,y,n in layout['legs']]
    for pieces in wire_paths.values():
        pieces[:]=[(*(V((*[c*.001 for c in warp(q.x*1000,q.y*1000)],q.z)) for q in (a,b)),r) for a,b,r in pieces]
    bpy.context.view_layer.update()
reshape()
def lidpt(u,v,h,a=32):
    co=cos(radians(a));si=sin(radians(a));u*=(800+WIDER)/800
    return V((-800-WIDER+u*co-h*si,v,1006+u*si+h*co))
