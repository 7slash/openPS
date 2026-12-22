"""Speaking lengths and tuning hardware, in the exact courses used for CAD."""
for (nm,a,b,r,k),pin in zip(scale['wires'],scale['pins']):
    d=(V(b)-V(a)).normalized()
    groupname='Bass strings' if k<=21 else 'Plain wire'
    if k<=21:
        cyl(a,V(a)+d*43,.605,'steel',groupname,9)
        cyl(V(a)+d*43,V(b)-d*24,r,'copper',groupname,12)
        cyl(V(b)-d*24,b,.60,'steel',groupname,9)
    else:cyl(a,b,r,'steel',groupname,9)
    x,y,z=pin
    spin(pin,Z,[(0,3.27),(9,3.27),(10,3.36),(16,3.36),(17,3.14),(24,3.14)],'steel','Tuning pins',12)
    cyl((x,y,866),a,.55,'steel','Tuning pins',9)
    cuboid((x,y,878),(4.9,4.9,8.2),'plated pin','Tuning pins',Matrix.Rotation(k*.164,3,'Z'))
    for zz in [863,865,867]:torus((x,y,zz),Z,3.3,.63,'nickel','Tuning pins',10,5)
    q=V(b)+d*20
    cyl(V(b)-d*6,q,.53,'steel','Bridge pins',9)
    cyl(q-V((0,0,24)),q+V((0,0,2.9)),1.44,'nickel','Bridge pins',10)
    torus(q,Z,1.98,.54,'steel','Bridge pins',12,6)
for i,(x,y,z,s,w,l) in enumerate(layout['damper_heads']):
    d=V((s*l,l,0))
    for dz,h,mat in [(6.65,10.6,'shadow'),(15.7,9.1,'ebony pore'),(21,1.8,'trim')]:
        a=V((x,y,z+dz))
        beam(a-d,a+d,w*2,h,mat,'Dampers',1.3 if mat=='ebony pore' else 0)
    for t in [-.66,.66]:
        a=V((x,y,z+21.9))+d*t
        cyl(a,a+V((0,0,.7)),1.23,'graphite','Dampers',9)
for label,seq in [('Bass saddle',runs[:8]),('Wound bridge',runs[8:22]),('Long bridge',runs[22:])]:
    for dz,w,h,mat in [(-34,31,32,'spruce'),(-12,27,17,'umber'),(-3.8,25,4.6,'graphite')]:
        rail([(x,y,z+dz) for _,(x,y,z),_ in seq],w,h,mat,label)
    rail([(x,y+39,z-5) for _,(x,y,z),_ in seq],21,8,'felt',label)
for i,j in [(54,152),(188,344),(356,438),(448,536)]:
    pts=[xy3(u,braid_y(u),870 if i<170 else 860.4) for u in range(i,j+1,2)]
    rail(pts,21,8,'felt','String braid')
# Separate polished bridge pins with winding tails and individual hitches.
for (nm,a,b,r,k),pin in zip(scale['wires'],scale['pins']):
    d=(V(b)-V(a)).normalized()
    head=V(b)-d*8
    end=V(b)+d*(29 if k<8 else 53 if k<22 else 45 if k<46 else 34)
    cyl(V(b)+d*18,end,.54,'steel','Back scale',9)
    cyl(end-V((0,0,23)),end+V((0,0,3.5)),1.65,'plated pin','Back scale',12,.4)
    torus(end,Z,2.13,.52,'steel','Back scale',11,5)
    for pt in (head,head+d*11):
        cyl(pt-V((1.15,0,8)),pt+V((.6,0,4.2)),1.12,'plated pin','Bridge pins',10,.38)
    if k<22:
        for j in range(11):
            torus(V(a)+d*(44+j*1.26),d,r,.235,'copper','Winding terminations',10,5)
            torus(V(b)-d*(26+j*1.26),d,r,.21,'copper','Winding terminations',10,5)
    vx,vy,vz=pin
    spin(pin,Z,[(0,5.1),(.7,5.1),(1.2,4.3),(1.9,3.55)],'bronze','Pin bushings',14)
    torus((vx,vy,vz+1.2),Z,4,.46,'gold edge','Pin bushings',12,5)
    cyl((vx,vy,vz+28),(vx,vy,vz+28.45),2.1,'nickel','Pin bushings',9)
# Velvet braid, speaking bridges and the curved agraffe row sit in layers.
for a,b in [(0,8),(8,22),(22,49),(49,67),(67,88)]:
    seq=runs[a:b]
    termination=[]; agraffe=[]
    for (x,y,z),(u,v,w),num in seq:
        d=(V((u,v,w))-V((x,y,z))).normalized()
        p=V((u,v,w))+d*(29 if a==0 else 53 if a==8 else 45 if a<46 else 34)
        termination.append(p-V((0,0,7.3)))
        q=V((x,y,z))+d*12
        agraffe.append(q-V((0,0,6)))
        cuboid(q-V((0,0,3.3)),(10.8,8.8,4.9),'gold edge','Agraffes')
        cyl((q.x,q.y,845),(q.x,q.y,z-5),2.8,'fine brass','Agraffes',12)
    rail(termination,15.2,7,'felt','Duplex felt')
    rail([p-V((0,0,7)) for p in termination],22,9,'plate','Duplex bearings')
    rail(agraffe,8,6,'bronze','Agraffes')
for i in (0,7,8,11,15,20,21,22,27,33,39,46,52,58,63,68,75,81,87):
    m=V(runs[i][1])
    cyl(m+V((0,0,1)),m+V((0,0,6)),2.35,'plated pin','Bridge pins',12,.75)
