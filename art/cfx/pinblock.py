"""Tuning pins and bridge caps on the concert scale."""
for nm,a,b,r,k in wires:
    i=int(nm[-1])
    x=a[0]+3.5*(i-2)+(3 if k==0 else 0)
    y=525+(i-1)*13
    rod(nm.replace('Wire','Pin'),'steel',(x,y,857),(x,y,878),3.45,.65,'Tuning pins')
for n,row,z in [('Bass_bridge',runs[:22],876),('Treble_bridge',runs[22:],855)]:
    path=[(p[0],p[1]) for _,p,_ in row]
    pts=offset(path,15)+offset(path,-15)[::-1]
    slab(n,'wood',pts,z,7 if n.startswith('Bass') else 13,1,'Bridge caps')
