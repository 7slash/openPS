"""Soundboard planking, scale furniture, perimeter screws and crown ribs."""
# Warm bronze perimeter with a rolled fillet above the flange.
edge=meta['edge']
def inset(path,d):
    out=[]
    for i,(x,y) in enumerate(path):
        x0,y0=path[max(0,i-1)];x1,y1=path[min(i+1,len(path)-1)]
        dx=x1-x0;dy=y1-y0;t=d/hypot(dx,dy)
        out.append((x-dy*t,y+dx*t))
    return out
rim=inset(edge,81)
rail([(x,y,880.7) for x,y in rim],6,5,'plate','Case mouldings')
rail([(x,y,898) for x,y in inset(edge,65)],2.25,3,'umber','Case mouldings')
rail([(x,y,988) for x,y in inset(edge,65)],1.8,2.4,'umber','Case mouldings')
rail([(x,y,971) for x,y in inset(edge,65)],2.1,1.1,'umber','Case mouldings')
rail([(x,y,860) for x,y in inset(edge,95)],15,9,'plate','Case mouldings')
inner_screws=inset(edge,108)
def bolt(x,y,z,size=1):
    v=V((x,y,z));g='Case screws'
    spin(v,Z,[(-1,16*size),(3,15*size),(6,13*size),(7,10*size)],'plate',g,24)
    torus(v+V((0,0,7)),Z,9*size,1.1*size,'bronze',g,20,6)
    cyl(v+V((0,0,7)),v+V((0,0,12)),7.5*size,'nickel',g,6,.65)
    cyl(v+V((0,0,12)),v+V((0,0,12.8)),4.7*size,'steel',g,12)
    cuboid(v+V((0,0,12.96)),(6.7*size,.9*size,.35),'graphite',g)
for x,y in inner_screws[1:-1:3]:bolt(x,y,854,.94)
for y in range(785,2380,210):
    bolt(-725,y,855,.82)
    cyl((-725,y,811),(-725,y,855),11,'plate','Case screws',24)
# Cast ribs, foot fillets and a central bead. Leave the face clean of lettering.
for a,b in [((-700,534),(-377,2531)),((-332,548),(-589,2480)),((-331,580),(-17,1560)),((-330,593),(170,1372)),((152,525),(201,1140)),((424,525),(470,954))]:
    p=V((*a,954));t=V((*b,954));d=(t-p).normalized();e=V((d.y,-d.x,0))
    for sign in [-1,1]:
        off=e*sign*8+V((0,0,-1.5))
        cyl(p+off,t+off,3.05,'plate','Trellis relief',14)
        beam(p+e*sign*11.3+d*9-V((0,0,28)),t+e*sign*11.3-d*9-V((0,0,28)),5,5,'plate','Trellis relief',2.3)
    cyl(p+d*15,t-d*15,1.55,'brass','Trellis relief',12)
    for h,dirn in [(p,d),(t,-d)]:
        q=h+dirn*33
        cyl(h-V((0,0,24)),q-V((0,0,24)),10,'plate','Trellis relief',20,1)
for x,y,r in layout['ports']:
    torus((x,y,856),Z,r+12,.95,'bronze','Port beads',48)
    spin((x,y,819),Z,[(0,r-1.2),(5,r-1.2),(20,r-1.2),(23,r-2.7),(25,r-2.7),(25,r)],'bronze','Port beads',48,True)
    cyl((x,y,815.1),(x,y,815.3),r+1,'spruce','Port beads',48)
# Continuous cast web along the pin field and the staggered duplex rail.
rail([(-705,509,859),(697,509,859)],9,8,'plate','Web')
for i in range(26):bolt(-687+i*54,509,858,.37)
for a,b in [(0,22),(22,50),(50,67),(67,88)]:
    row=runs[a:b];z=row[0][0][2]
    rail([(x,589,z-3.2) for (x,_,_),_,_ in row],6,9,'brass','Pressure rails')
    for k,((x,_,_),_,voices) in enumerate(row):
        for j in [-1,1]:
            cyl((x+j*3.2,633,z-4),(x+j*3.2,633,z+2.8),1.85,'brass','Pressure rails',12,.5)
        if not k%4:
            cyl((x,589,855),(x,589,z+3.4),3,'nickel','Pressure rails',12,.5)
            cuboid((x,589,z+3.6),(4.5,.7,.25),'graphite','Pressure rails')
# Winding relief at the point where the copper winding starts, then the hitch loop.
for nm,start,end,r,k in scale['wires']:
    dv=(V(end)-V(start)).normalized()
    at=V(end)+dv*22
    torus(at,Z,2.1,.53,'steel','Hitch loops',10,5)
    if k<=21:
        for i in range(14):
            torus(V(end)-dv*(19+i*1.22),dv,r,.21,'copper','Wound ends',10,5)
# Separate rosewood caps on the two bridges. Two staggered rows of bridge pins.
for row in [runs[:22],runs[22:]]:
    rail([(x,y-15,z-6) for _,(x,y,z),_ in row],3.5,6,'umber','Bridge carving')
    for a,b,voices in row:
        d=(V(b)-V(a)).normalized()
        for i in range(voices):
            at=V(b)+V(((i-(voices-1)/2)*4.1,0,0))-d*10
            cyl(at-V((0,0,6)),at+V((.6,0,3)),1.04,'steel','Bridge carving',9)
