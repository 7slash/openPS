"""Foundry fillets, pressure bars, duplex bearing pins and small hardware."""
# Bright rolled crest on the entire connected web, including its interior eyes.
web_obj=objects['Continuous cast plate web']
web_obj.data.materials.append(materials['gold edge'])
web_obj.data.materials.append(materials['fine brass'])
for face in web_obj.data.polygons:
    z=face.center.z
    if .9496<z<.9523:face.material_index=1
    elif .9451<z<=.9496:face.material_index=2

# Raised continuous ribs follow the gently flared profile. The rails are
# closed in plan, with shared rings at every station including the return.
def bead(name,knots,r,material,group_name,closed=False,steps=10):
    pts=list(map(V,knots));v=[];faces=[];num=len(pts)
    for i,p in enumerate(pts):
        before=pts[(i-1)%num] if i or closed else p
        after=pts[(i+1)%num] if i+1!=num or closed else p
        d=(after-before).normalized()
        t=V((d.y,-d.x,0)).normalized()
        up=t.cross(d).normalized()
        for k in range(steps):
            th=2*pi*k/steps
            v.append(p+t*(r*cos(th))+up*(r*sin(th)))
    for i in range(num if closed else num-1):
        for j in range(steps):
            a=i*steps+j;b=i*steps+(j+1)%steps
            faces.append((b,a,(a+steps)%len(v),(b+steps)%len(v)))
    if not closed:
        faces.extend([tuple(range(steps)),tuple(reversed(range(len(v)-steps,len(v))))])
    return mesh(name,v,faces,material,group_name)
for i,p in enumerate(layout['web']):
    if (poly_area(p)>0)!=(i==0):p=p[::-1]
    curvepts=[]
    for j,(x,y) in enumerate(p):
        u=V((x,y))-V(p[j-1]);w=V(p[(j+1)%len(p)])-V((x,y))
        u.normalize();w.normalize()
        norm=(u+w)/max(.72,1.+u.dot(w))
        curvepts.append((x-norm.y*5.9,y+norm.x*5.9,952.66))
    bead('Foundry line %d'%i,curvepts,.84,'gold edge','Cast mouldings',True,8)
for depth,z,r in [(65,914,1.1),(84,879,2.2),(97,855,2.75)]:
    bead('Liner fillet',[(x,y,z) for x,y in inset(edge,depth)],r,'bronze' if depth<80 else 'gold edge','Case mouldings')
# These recesses see the soundboard through a deep neck. The sheltered spruce
# has a much lower diffuse level than the open field, with the same grain.
grain('sheltered spruce',(.062,.026,.009),(.149,.074,.018),(740,4,4),.51,.02)
for i,(x,y,r) in enumerate(layout['ports']):
    cyl((x,y,811.7),(x,y,812.32),r+4,'sheltered spruce','Port throats',72)
    torus((x,y,863.4),Z,r+2.86,1.35,'gold edge','Port throats',72)
    torus((x,y,855.4),Z,r+18.7,1.15,'gold edge','Port throats',72)
    torus((x,y,855.85),Z,r+20.6,.53,'cast shade','Port throats',72)
# Cast flares are seated on the frame with dished nickel washers.
def fastener(XY,sz,height):
    x,y=XY
    spin((x,y,height),Z,[(-.3,sz*1.84),(.86,sz*1.78),(2.8,sz*1.63),(4.2,sz*1.31),(4.6,sz*1.2)],'gold edge','Crown washers',36)
    torus((x,y,height+4.9),Z,sz*1.1,.98,'bronze','Crown washers',26)
    spin((x,y,height+4.5),Z,[(0,sz),(2.1,sz),(3.4,sz*.8),(4.4,sz*.51),(4.7,sz*.14)],'plated pin','Crown washers',24)
    cuboid((x,y,height+9.3),(sz*1.12,.91,.48),'quenched','Crown washers',Matrix.Rotation(.4,3,'Z'))
for u,v,r in [(53,894,6.7),(151,893,7.1),(180,893,7.1),(347,894,6.7),(441,894,6.7),
              (118,345,5.5),(62,76,6.4),(159,54,6.8),(527,797,5.1)]:
    fastener(xy(u,v),r,953.1)
for u,v in [(256,436),(345,613),(434,683),(527,893)]:
    fastener(xy(u,v),6.2,854.2)
# Raised corner fillets at the triangular shoe. The red braid runs behind it.
for side in [-1,1]:
    bead('Bass shoe', [xy3(168+side*(4+14*(j/22)**1.22)-3*j/22,824+69*j/22,952.35) for j in range(23)],1.52,'gold edge','Cast mouldings')
# Ramp shoulders blend out of the raised web into each bearing pad.
for u,v,half,depth in [(165,888,15,18),(53,889,4.3,12),(347.5,890,4.1,12),(441,890,4.1,12)]:
    x,y=xy(u,v)
    rect_loft('Plate foot',x,y,[(854,2*half*SX+10,depth*5+12,8),
              (858,2*half*SX+4,depth*5+4,6),(870,2*half*SX,depth*5,5),
              (897,1.9*half*SX,depth*4.8,5),(912,1.94*half*SX,depth*4.8,5),
              (921,2*half*SX,depth*5,5)],'plate','Plate feet')
# A narrow bright arris on each bearing, then the short steel lengths beyond it.
for start,stop in [(0,8),(8,22),(22,49),(49,67),(67,88)]:
    row=runs[start:stop]
    for i,(a,b,voices) in enumerate(row):
        d=(V(b)-V(a)).normalized()
        normal=V((d.y,-d.x,0))
        p=V(b)+d*(27 if start==0 else 53 if start==8 else 45 if start==22 else 34)
        q=V(b)-d*7
        for v in range(voices):
            loc=q+normal*(v-(voices-1)/2)*3.75
            cyl(loc-V((0,0,3)),loc+V((-.53,.37,6.4)),1.235,'plated pin','Bridge bearing pins',12,.3)
        at=p+d*(13+(i%2)*5.25)
        spin(at,Z,[(-21,2.45),(3,2.45),(4.1,2.25),(5.3,1.3)],'plated pin','Hitch row',16)
        cyl(p,at,.63,'nickel','Hitch row',8)
        torus(at,Z,2.9,.61,'steel','Hitch row',14,6)
        # Termination ramp and side of the notched cap.
        beam(q-d*7,q+d*4,8.7,2.15,'umber','Cap notches')
        t=V(a)+d*20
        if start<49:
            spin(t,Z,[(-9,3.35),(-2,4.25),(1.3,4.25),(2.6,3.75),(3.1,2)],'fine brass','Agraffes',16)
            cyl(t-V((0,0,7)),t+V((0,0,6)),1.45,'nickel','Agraffes',10)
    # The red felt strip lies under the short afterlengths at the hitch bank.
    strip=[]
    for a,b,_ in row:
        d=(V(b)-V(a)).normalized()
        strip.append(V(b)+d*(31 if start==0 else 54 if start==8 else 45 if start==22 else 34)-V((0,0,4.5)))
    rail(strip,14,6.1,'felt','String braid')
for u0,u1 in [(55,160),(181,344),(355,438),(449,533)]:
    bead('Bearing edge',[xy3(u,front_curve(u)+2.8,952.4) for u in range(u0,u1,2)],1.16,'gold edge','Cast mouldings')
# Socket on the small unmarked cap at the treble end.
x,y,r=layout['cup']
spin((x,y,840),Z,[(0,r-6),(3,r-5),(8,r-6),(8,r-9),(2,r-10)],'bronze','Recess',56,True)
torus((x,y,847.5),Z,r-9,1.1,'fine brass','Recess',52)
# A low crown emerges from the outer wall and curls round the bass hitch bank.
def arc(a,b,c,d,steps=45):
    a,b,c,d=[V(p) for p in (a,b,c,d)]
    pts=[]
    for i in range(steps+1):
        t=i/steps;s=1-t
        pts.append(a*s**3+b*(3*s**2*t)+c*(3*s*t*t)+d*t**3)
    return pts
def piano_path(a,b,c,d,z):
    return [V(xy3(q.x,q.y,z)) for q in arc(a,b,c,d)]
crest=piano_path((161,74),(229,98),(256,211),(281,344),856)
bead('Crown cove',crest,5.8,'plate','Crown carving')
bead('Crown bead',[p+V((-3,0,5)) for p in crest],1.64,'gold edge','Crown carving')
for j in [0,1]:
    approach=piano_path((161,87+13*j),(221,106+18*j),(249,202+42*j),(269-6*j,327+10*j),862+1.2*j)
    rail(approach,14.5,8.3,'felt','Hitch lining')
    # Staggered heads reflect light down the edge of the bell.
    for i in range(1,45,2):
        p=approach[i]+V((2.9*j,0,2.4))
        spin(p,Z,[(-12,2.45),(2.5,2.65),(5.2,2.65),(7,1.9)],'plated pin','Crown pins',16)
        torus(p,Z,3.1,.52,'nickel','Crown pins',14,6)
        dest_pt=approach[min(i+1,45)]-V((8.1+6*j,0,2))
        cyl(p,dest_pt,.61,'steel','Crown pins',7)
# Bright pin rake along the curved treble termination. Each tail sits between
# its own two pins instead of sharing a transverse cylinder with its neighbour.
for i in range(26,88):
    a,b,voices=runs[i]
    d=(V(b)-V(a)).normalized()
    at=V(b)+d*(48 if i<46 else 39)
    normal=V((d.y,-d.x,0))
    for j in range(voices):
        pos=at+normal*((j-1)*3.5)+d*(9.1*j)
        cyl(pos-V((0,0,14)),pos+V((0,0,9.3)),1.92,'plated pin','Duplex hitch',12,.25)
        cyl(pos+V((0,0,9.3)),pos+V((0,0,9.65)),1.52,'steel','Duplex hitch',12)
        cyl(pos+V((0,0,3)),pos-d*(19+8.85*j),.48,'steel','Duplex hitch',8)
# Duplex mute near the bass corner and small wear plate under the prop.
rail([xy3(x,150-(x-101)*.26,882) for x in range(101,144,3)],10,6,'felt','Bass backing')
for y in [744,796]:
    for x in [660,699]:
        cyl((x,y,947.5),(x,y,950.1),3.2,'bronze','Stay',20,.56)
        cuboid((x,y,950.25),(4.1,.9,.37),'quenched','Stay')
# Hinge escutcheons on the inner wall, each with two slotted screw heads.
for y in (688,1423,2385):
    box('Hinge cheek',(-736.3,y,976),(4.5,67,48),'brass',2,'Hinges')
    box('Hinge web',(-767.2,y,1002.7),(63,67,3.8),'brass',1.2,'Hinges')
    for dy in (-18,18):
        cyl((-734.2,y+dy,975),(-731.1,y+dy,975),4.8,'gold edge','Hinges',18,.75)
        cuboid((-730.92,y+dy,975),(.27,6.9,1.2),'cast shade','Hinges')
    # Through screws on the horizontal leaf remain visible in the plan study.
    for dx in (-16,16):
        for dy in (-19,19):
            p=(-767.2+dx,y+dy,1004.55)
            spin(p,Z,[(-.25,5.7),(.12,5.4),(1.15,4.6),(1.5,3.8)],'gold edge','Hinges',24)
            torus(p,Z,5.6,.53,'bronze','Hinges',24,7)
            cuboid((p[0],p[1],1006.1),(7.35,1.15,.21),'quenched','Hinges',Matrix.Rotation(.53+dy*.037+dx*.015,3,'Z'))
# Recessed hex-head fastener in a dark seat, with a turned brass retaining ring.
x,y,r=layout['cup']
cyl((x,y,844.5),(x,y,845.6),r-11,'ebony','Recess',48)
torus((x,y,846.3),Z,12.4,.82,'gold edge','Recess',40,8)
cyl((x,y,845.6),(x,y,849.1),9.45,'fine brass','Recess',6,.96)
cyl((x,y,849.1),(x,y,849.3),4.3,'quenched','Recess',6)
for i in range(8):
    t=pi*i/4
    cyl((x+16*cos(t),y+16*sin(t),845.6),(x+16*cos(t),y+16*sin(t),846.5),1.38,'fine brass','Recess',12,.25)
