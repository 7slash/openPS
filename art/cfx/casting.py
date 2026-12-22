"""Cast shoulders, rolled ports and bearing seats on the surveyed concert plate."""
from mathutils.geometry import tessellate_polygon
exec(compile((src/'drawing.py').read_text(),str(src/'drawing.py'),'exec'))
scale=json.loads((work/'strings.json').read_text())
runs=scale['runs']
edge=meta['edge']
shader('gold edge',(.79,.389,.115),.21,.81,.23,.12)
shader('cast shade',(.275,.071,.0125),.315,.68,.115)
shader('fine brass',(.62,.296,.077),.23,.89,.22)
shader('quenched',(.124,.115,.105),.185,.94,.17)
shader('plated pin',(.543,.507,.459),.16,.94,.27)
shader('green baize',(.031,.093,.057),.79)
def inset(path,d):
    out=[]
    for i,(x,y) in enumerate(path):
        x0,y0=path[max(0,i-1)];x1,y1=path[min(i+1,len(path)-1)]
        dx=x1-x0;dy=y1-y0;t=d/hypot(dx,dy)
        out.append((x-dy*t,y+dx*t))
    return out
def poly_area(p):
    return sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(p,p[1:]+[p[0]]))/2
def rolled_outline(name,outline,section,mat,groupname):
    """Give a continuous casting a moulded section, including all three eyes."""
    loops=[]
    for i,p in enumerate(outline):
        loop=p if (poly_area(p)>0)==(i==0) else p[::-1]
        loops.append([V((x,y,0)) for x,y in loop])
    basis_xy=[]
    for loop in loops:
        knots=[]
        for i,w in enumerate(loop):
            a=(w-loop[i-1]).normalized();b=(loop[(i+1)%len(loop)]-w).normalized()
            m=(a+b)/max(1.+a.dot(b),.72)
            knots.append(V((-m.y,m.x,0)))
        basis_xy.append(knots)
    verts=[];faces=[]
    per=sum(map(len,loops))
    for level,(t,z) in enumerate(section):
        rings=[]
        for loop,inside in zip(loops,basis_xy):
            points=[a+d*t+V((0,0,z)) for a,d in zip(loop,inside)]
            rings.append(points)
            j=len(verts);verts.extend(points)
            if level:
                for k in range(len(points)):
                    a=j+k;b=j+(k+1)%len(points)
                    faces.append((a-per,b-per,b,a))
        if level in (0,len(section)-1):
            for a,b,c in tessellate_polygon(rings):
                a+=level*per;b+=level*per;c+=level*per
                if ((verts[b]-verts[a]).cross(verts[c]-verts[a]).z>0)==(level==0):a,b=b,a
                faces.append((a,b,c))
    return mesh(name,verts,faces,mat,groupname)
# The neck broadens into each arm as a single surface. No separate bars at the X.
objects['Cast_frame'].hide_render=True
section=[(2.6,916),(.7,916.75),(0,918.6),(0,945)]
section.extend((5.55*(1-cos(j*pi/18)),945+7.9*sin(j*pi/18)) for j in range(1,10))
section.extend([(6.2,953.0),(6.7,953.015)])
rolled_outline('Continuous cast plate web',layout['web'],section,'plate','Harp')
# Perimeter lip, visible liner and string bedding.
for d,z,w,h,m in [(65,900,2.4,3,'umber'),(64,985,2,1.6,'umber'),(64,972,1.4,1.8,'umber'),
                  (76,879,7,4,'plate'),(86,858,12,10,'plate'),(93,856,5,4,'gold edge')]:
    rail([(x,y,z) for x,y in inset(edge,d)],w,h,m,'Case mouldings')
rail([(x,y,854) for x,y in layout['apron']],9,6,'plate','Bridge flange')
def bolt(p,r=8,g='Cap screws',brass=False):
    p=V(p)
    spin(p,Z,[(-.8,r*1.68),(.5,r*1.62),(2,r*1.46),(2.2,r*1.27)],'plate',g,28)
    torus(p+V((0,0,2.5)),Z,r*1.08,.72,'bronze',g,22,6)
    cyl(p+V((0,0,2)),p+V((0,0,6)),r,'fine brass' if brass else 'plated pin',g,12,1.2)
    cuboid(p+V((0,0,6.18)),(r*1.5,r*.175,.4),'quenched',g,Matrix.Rotation(.54,3,'Z'))
for u,v,r in layout['lands']:
    x,y=xy(u,v)
    if v>=890 or v<90:bolt((x,y,952.8),7.75)
    spin((x,y,854),Z,[(0,1.1*r*SX),(5,r*SX),(31,.72*r*SX),(55,.78*r*SX),(62,r*SX*.9)],'plate','Cast feet',28)
bolt(xy3(117.4,345,953),6.5)
# Number and placement follow the full-height reference. Rolled lips turn down
# into deep, shaded mouths with the grain of the soundboard visible below.
for i,(x,y,r) in enumerate(layout['ports']):
    spin((x,y,854),Z,[(-4,r+23),(0,r+23),(1.1,r+19),(4,r+16),(7.8,r+14),
                       (10.8,r+10.5),(12,r+6),(10.5,r+3.7),(7,r+.3),(2,r-1.1),
                       (-16,r-1.1),(-16,r+1)],'plate','Port mouldings',88,True)
    torus((x,y,865.7),Z,r+8,.87,'gold edge','Port mouldings',88,8)
    torus((x,y,854.3),Z,r+23,.58,'cast shade','Port mouldings',88,6)
    spin((x,y,814),Z,[(0,r-1),(9,r-1),(23,r-1.2),(28,r-1.3),(28,r+1),(0,r+1)],'bronze','Port mouldings',72,True)
x,y,r=layout['cup']
spin((x,y,854),Z,[(-1,r+17),(2,r+11),(8,r+6),(9,r+3),(6,r),(0,r-1),(-15,r-3),(-15,r+2)],'plate','Recess',64,True)
torus((x,y,862.5),Z,r+4,1,'gold edge','Recess',64)
# No maker's emblems or lettering. This location carries a blank inset.
cyl((x,y,838),(x,y,845),r-4,'umber','Recess',64,1.4)
for j,p in enumerate(inset(edge,74)):
    if j in (1,7,13,19,26,32,40,49,57,65,73,82,89,95,101,107):bolt((*p,881),6.2)
for u,v in [(51,895),(149,895),(181,895),(349,895),(440,895),(530,895),(258,437),(345,613),(435,683)]:
    if u in (149,181,349,440):continue
    bolt(xy3(u,v,854),6.7)
rail([xy3(i,901,855) for i in (49,538)],8,9,'plate','Front casting')
rail([xy3(i,905,853) for i in (49,538)],7,9,'felt','Front casting')
for n in ('stringwork',):
    f=src/(n+'.py')
    exec(compile(f.read_text(),str(f),'exec'))
