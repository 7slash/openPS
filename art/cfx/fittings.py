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
# Keep each wire's identity when the cylinders and winding ends are merged
# into shared meshes. The camera must see the wire itself, even at crossings.
wire_paths=defaultdict(list)
wire_faces=defaultdict(dict)
wire_owner={}
def tag_wire(name,batch,first):
    faces=range(first,len(batches[batch][1]))
    wire_faces[batch].update(dict.fromkeys(faces,name))

def wire_piece(name,a,b,r,mat,group_name,sides=20):
    batch=(group_name,mat)
    start=len(batches[batch][1])
    cyl(a,b,r,mat,group_name,sides)
    tag_wire(name,batch,start)
    wire_paths[name].append((V(a)*.001,V(b)*.001,r*.001))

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
        if not v:continue
        obj=mesh(g+' • '+m,v,f,m,g,0,True)
        if (g,m) in wire_faces:wire_owner[obj]=wire_faces[g,m]
    batches.clear()
    wire_faces.clear()
Z=(0,0,1);X=(1,0,0);Y=(0,1,0)

for script in ['metalwork','cabinet']+(['casting','finishing'] if stage>=7 else []):
    f=src/(script+'.py')
    exec(compile(f.read_text(),str(f),'exec'))
flush()
