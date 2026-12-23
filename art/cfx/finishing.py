"""Foundry fillets, pressure bars, duplex bearing pins and small hardware."""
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
for u,v,r in [(117.4,345,6.5),(62,76,6.4),(159,54,6.8),(527,797,5.1)]:
    fastener(xy(u,v),r,953.015-bell_sections(u,v)[0]*bell_sections(u,v)[2])
# A coved rim supports each washer. Leave the bore visible when the
# hardware is removed in the foundry view.
for u,v in layout['studs']:
    spin(xy3(u,v,854),Z,[(-1,16),(.35,14),(2,10),(3.25,8),(3.25,4.7),(-2,4.7)],
         'plate','Cast seats',36,True)
    fastener(xy(u,v),5.45,856.4)
for u,v in layout['seats']:
    z=865.4 if u<500 else 854
    spin(xy3(u,v,z),Z,[(-10,15),(-4.5,16),(-1.5,14.7),(1,13.8),(3.3,12),
                       (3.75,10.3),(3.75,5.35),(-10,5.35)],'plate','Cast seats',44,True)
    fastener(xy(u,v),6.1,z+3.28)
# Low curved thickenings around the two treble buttresses.
for u,v in [(356.4,615.5),(449.4,689.5)]:
    spin(xy3(u,v,854),Z,[(-.9,19),(.7,17),(1.8,14.2),(5,11.2),
                       (9,9.8),(11.5,8),(12.5,4.4)],'plate','Cast seats',36)
    fastener(xy(u,v),4.6,869.2)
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
        # Termination ramp and side of the notched cap.
        beam(q-d*7,q+d*4,8.7,2.15,'umber','Cap notches')
        t=V(a)+d*20
        if start<49:
            spin(t,Z,[(-9,3.35),(-2,4.25),(1.3,4.25),(2.6,3.75),(3.1,2)],'fine brass','Agraffes',16)
            cyl(t-V((0,0,7)),t+V((0,0,6)),1.45,'nickel','Agraffes',10)
    # The red felt strip lies under the short afterlengths at the hitch bank.
    if start<22:continue
    strip=[]
    for a,b,_ in row:
        d=(V(b)-V(a)).normalized()
        strip.append(V(b)+d*(31 if start==0 else 54 if start==8 else 45 if start==22 else 34)-V((0,0,4.5)))
    rail(strip,14,6.1,'felt','String braid')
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
# Every tail now arrives at its own bored seat. Use the same coordinates
# as the CAD sketches so the felt and hitch heads cannot drift off the wires.
holes=layout['bass_drills']+layout['table_drills']+layout['bell_drills']
assert len(holes)==len(scale['wires'])==243
singles=[];wound=[]
for (x,y,r),(_,a,b,_,k) in zip(holes,scale['wires']):
    bass=k<22
    floor_z=848 if 22<=k<45 else 854
    top=872 if bass else 869
    end=V((x,y,top))
    start=V(b)
    direction=(end-start).normalized()
    normal=V((direction.y,-direction.x,0)).normalized()
    tangent=end+normal*(r+.25)
    gauge=.77 if bass else .47
    cyl(start,tangent,gauge,'nickel' if bass else 'steel','Hitch tails',10)
    if bass:
        (singles if k<8 else wound).append((start,end))
    cyl((x,y,floor_z-10),end+V((0,0,6)),r-.15,'plated pin','Duplex hitch',16,.42)
    torus(end,Z,r+.18,gauge,'steel','Duplex hitch',18,6)
    cyl(end-normal*(r+.2),end-direction*13-normal*.9,gauge,'nickel','Hitch tails',9)
for bank in (singles,wound):
    for t,width in [(.88,14),(.075 if bank is singles else .22,13)]:
        pts=[a.lerp(b,t)-V((0,0,3.7)) for a,b in bank]
        pts[0]+=(pts[0]-pts[1]).normalized()*(41 if bank is singles else 11)
        pts[-1]+=(pts[-1]-pts[-2]).normalized()*(46 if bank is singles else 14)
        rail(pts,width,6.2,'felt','Hitch lining')
        if t>.5:
            rail([p-V((0,0,9.5)) for p in pts],width+5,14.1,'plate','Duplex bearings')
# Rolled lip on the high ledge. The top of the roll follows the change
# in level at the rear of the window, including the two rounded shoulders.
eye=layout['web'][1]
if poly_area(eye)>0:eye=eye[::-1]
border=[]
for i,p in enumerate(eye):
    a=(V(p)-V(eye[i-1])).normalized()
    b=(V(eye[(i+1)%len(eye)])-V(p)).normalized()
    v=V(p)+V((-(a.y+b.y),a.x+b.x))*3.8
    up,_,h=bell_sections(*survey(*v))
    border.append((*v,952.71-up*h))
bead('Bass window arris',border,1.35,'plate','Cast seats',True,12)
# Small wear plate under the prop.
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
