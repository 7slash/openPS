"""Small features on the exported B-rep. Use the same millimetre coordinates."""
from collections import defaultdict
batches=defaultdict(lambda:[[],[]])
def basis(axis):
    d=V(axis).normalized()
    u=d.orthogonal().normalized();v=d.cross(u)
    return d,u,v
def spin(base,axis,section,mat,g='Turned hardware',steps=24,closed=False):
    d,u,v=basis(axis)
    verts,faces=batches[g,mat]
    k=len(verts); base=V(base)
    radials=[cos(2*pi*i/steps)*u+sin(2*pi*i/steps)*v for i in range(steps)]
    for z,r in section:
        o=base+d*z
        verts.extend(o+e*r for e in radials)
    for j in range(len(section)-(not closed)):
        a=k+j*steps;b=k+((j+1)%len(section))*steps
        for i in range(steps):
            ip=(i+1)%steps
            faces.append((a+i,a+ip,b+ip,b+i))
    if not closed:
        faces.append(tuple(reversed(range(k,k+steps))))
        faces.append(tuple(range(k+(len(section)-1)*steps,k+len(section)*steps)))
def cyl(a,b,r,mat,g='Turned hardware',steps=18,edge=0):
    h=dist(a,b);e=min(edge,h*.45,r*.55)
    profile=[(0,r-e),(e,r),(h-e,r),(h,r-e)] if e else [(0,r),(h,r)]
    spin(a,V(b)-V(a),profile,mat,g,steps)
def torus(o,axis,r,t,mat,g='Turned hardware',steps=40,sides=10):
    spin(o,axis,[(t*sin(i*2*pi/sides),r+t*cos(i*2*pi/sides)) for i in range(sides)],mat,g,steps,True)
def cuboid(center,dims,mat,g='Cabinet trim',rot=None):
    verts,faces=batches[g,mat];i=len(verts)
    o=V(center)
    for z in [-1,1]:
        for x,y in [(-1,-1),(1,-1),(1,1),(-1,1)]:
            p=V((x*dims[0]/2,y*dims[1]/2,z*dims[2]/2))
            verts.append((rot@p if rot else p)+o)
    for f in [(0,3,2,1),(4,5,6,7)]+[(j,(j+1)%4,(j+1)%4+4,j+4) for j in range(4)]:
        faces.append(tuple(i+k for k in f))
def beam(a,b,width,h,mat,g='Harp',bev=0):
    u=V(b)-V(a);R=Euler((0,-atan2(u.z,hypot(u.x,u.y)),atan2(u.y,u.x))).to_matrix()
    center=(V(a)+V(b))*.5
    if bev:return box(g,center,(u.length,width,h),mat,bev,g,R.to_euler())
    cuboid(center,(u.length,width,h),mat,g,R)
def rail(points,width,height,mat,g,bev=0):
    # Mitred continuous four-sided section through all the waypoints.
    verts,faces=batches[g,mat];i=len(verts)
    path=list(map(V,points))
    for j,p in enumerate(path):
        dv=path[min(j+1,len(path)-1)]-path[max(j-1,0)]
        n=V((-dv.y,dv.x,0)).normalized()*width/2
        dz=V((0,0,height/2))
        verts.extend([p-n-dz,p+n-dz,p+n+dz,p-n+dz])
    for j in range(len(path)-1):
        a=i+4*j
        for k in range(4):
            h=(k+1)%4
            faces.append((a+k,a+h,a+h+4,a+k+4))
    e=i+4*(len(path)-1);faces.extend([(i+3,i+2,i+1,i),(e,e+1,e+2,e+3)])
def flush():
    for (g,m),(v,f) in batches.items():
        if v:mesh(g+' • '+m,v,f,m,g,0,True)
    batches.clear()
Z=(0,0,1);X=(1,0,0);Y=(0,1,0)
scale=json.loads((work/'strings.json').read_text());runs=scale['runs']
# Wires use their exact CAD centerlines. Bass strings pass above the treble choirs.
for n,a,b,r,k in scale['wires']:
    d=(V(b)-V(a)).normalized();z=a[2]
    g='Bass strings' if k<=21 else 'Plain wire'
    if k<=21:
        cyl(a,V(a)+d*68,.61,'steel',g,10)
        cyl(V(a)+d*68,V(b)-d*18,r,'copper',g,12)
        cyl(V(b)-d*18,b,.6,'steel',g,10)
        for j in range(7):
            torus(V(a)+d*(68+j*1.25),d,r,.22,'brass',g,12,6)
    else:cyl(a,b,r,'steel',g,9)
    # Pin block, rings, open steel ends and separate hitch pins.
    x,y,_=a
    sy=525+(int(n[-1])-1)*13
    sx=x+3.5*(int(n[-1])-2)+(3 if k==0 else 0)
    spin((sx,sy,856),Z,[(0,3.6),(12,3.6),(13,3.45),(21,3.45),(22,2.8)],'steel','Tuning pins',10)
    cyl((sx,sy,871),a,.58,'steel','Tuning pins',8)
    for zz in [865,867,869]:torus((sx,sy,zz),Z,3.5,.68,'nickel','Tuning pins',12,5)
    x,y,z=b
    cyl((x,y,841),(x,y,z+4),1.48,'nickel','Bridge pins',9)
    cyl(V(b)-d*3,V(b)+d*24,.52,'steel','Bridge pins',8)
    cyl(V(b)+d*23-V((0,0,29)),V(b)+d*23+V((0,0,2)),1.45,'steel','Bridge pins',8)
# Rosewood-capped maple bridges and crimson string braid.
for groupname,seq in [('Bass bridge',runs[:22]),('Treble bridge',runs[22:])]:
    for offsetz,w,h,m in [(-36,43,34,'spruce'),(-10,38,16,'umber'),(-2.4,35,3.2,'graphite')]:
        rail([(x,y,z+offsetz) for _,(x,y,z),_ in seq],w,h,m,groupname)
    rail([(x,y+23,z-4) for _,(x,y,z),_ in seq],17,8,'felt',groupname)
for a,b in [(0,22),(22,50),(50,67),(67,88)]:
    row=runs[a:b];z=row[0][0][2]
    rail([(x,603,z-3.6) for (x,_,_),_,_ in row],18,7,'felt','String braid')
    for (x,y,zz),_,n in row:
        cuboid((x,632,z-4),(min(12,n*3.8+3),11,6),'brass','Agraffes')
        cyl((x,632,849),(x,632,z-6),3,'brass','Agraffes',10)
# Individually modelled damper heads and felt pads.
if 'Damper_bank' in objects:objects['Damper_bank'].hide_render=True
for i,(a,b,num) in enumerate(runs[:68]):
    d=(V(b)-V(a)).normalized()
    mid=V(a)+d*((749-a[1])/d.y)
    w=13.3 if i<22 else 11.05
    l=2*min(46-22*i/68,max(7,(b[1]-680)*.14))
    y=749 if b[1]>815 else b[1]-l/2-15
    if 22<=i<28:y=675+12*(i-22);l=52+4*(i-22)
    mid=V(a)+d*((y-a[1])/d.y)
    for z,h,mat in [(7,12,'shadow'),(18,9,'ebony'),(23.8,2,'trim')]:
        p=mid+V((0,0,z))
        beam(p-d*l/2,p+d*l/2,w,h,mat,'Dampers',1.15 if mat=='ebony' else 0)
    for u in [-.31,.31]:
        p=mid+d*(l*u)
        cyl(p+V((0,0,24)),p+V((0,0,25)),1.8,'graphite','Dampers',10)
# Rolled cast-iron mouths and recesses.
for i,(x,y,r) in enumerate(layout['ports']):
    spin((x,y,854),Z,[(-1,r+12),(2,r+11),(5,r+8),(6,r+4),(4,r+.9),(1,r-1.1),(-10,r-1.1),(-10,r+1)],'plate','Plate moulding',64,True)
    torus((x,y,858.7),Z,r+6,1.6,'brass','Plate moulding',64)
    cyl((x,y,813),(x,y,815),r+2,'umber','Plate moulding',48)
rail([(x,y,856) for x,y in layout['apron']],12,8,'plate','Plate moulding')
for idx,(x,y) in enumerate([(-700,538),(-332,541),(152,541),(425,541),(-377,2531),(-589,2480),(-17,1560),(170,1372),(201,1140),(470,954)]):
    spin((x,y,949),Z,[(-27,16),(0,19),(5,17),(7,12)],'plate','Crown bolts',24)
    cyl((x,y,955),(x,y,963),8,'nickel','Crown bolts',6,1.3)
    torus((x,y,956),Z,10,1.4,'brass','Crown bolts',24)
for i in range(32):
    x=-682+i*43
    cyl((x,512,857),(x,512,860),4,'nickel','Pin field',12)
for file in ['metalwork.py','cabinet.py','casting.py']:
    if (src/file).exists():exec((src/file).read_text())
flush()
