"""Speaking lengths and tuning hardware, in the exact courses used for CAD."""
for (nm,a,b,r,k),pin in zip(scale['wires'],scale['pins']):
    d=(V(b)-V(a)).normalized()
    groupname='Bass strings' if k<WOUND else 'Plain wire'
    fine=8 if os.getenv('LIVE') else 20
    if k<WOUND:
        wire_piece(nm,a,V(a)+d*43,.605,'steel',groupname)
        wire_piece(nm,V(a)+d*43,V(b)-d*24,r,'copper',groupname,fine+4)
        wire_piece(nm,V(b)-d*24,b,.60,'steel',groupname)
    else:wire_piece(nm,a,b,r,'steel',groupname,fine)
    x,y,z=pin
    spin(pin,Z,[(0,3.27),(9,3.27),(10,3.36),(16,3.36),(17,3.14),(24,3.14)],'steel','Tuning pins',12)
    wire_piece(nm,(x,y,866),a,.55,'steel','Tuning pins')
    cuboid((x,y,878),(4.9,4.9,8.2),'plated pin','Tuning pins',Matrix.Rotation(k*.164,3,'Z'))
    for zz in [863,865,867]:torus((x,y,zz),Z,3.3,.63,'nickel','Tuning pins',10,5)
# Damper heads: a lacquered block, a thin red cloth and white felt that is cut
# into wedges. The wedges reach down between the strings of a course.
shader('damper lacquer',(.0032,.0030,.0034),.17,.01,.55,.06)
shader('damper cloth',(.40,.006,.014),.85)
shader('damper felt',(.83,.80,.735),.95)
def damper(i,x,y,z,s,w,l):
    xs=sorted(a[0] for _,a,_,_,k in scale['wires'] if k==i)
    pitch=(xs[-1]-xs[0])/max(1,len(xs)-1)
    e=w*.93
    if len(xs)==3:half=[(e,8),(e,4.6),(pitch*1.02,.4),(pitch*.60,-3.4),(.4,-3.4)];notch=[(0,3.6)]
    elif len(xs)==2:half=[(e,8),(e,4.2),(pitch*.55,.2),(pitch*.24,-3.4)];notch=[]
    else:half=[(e,8),(e,1.2),(e*.86,-1.8),(2.2,-1.8)];notch=[(0,2.4)]
    def part(tag,half,notch,mat,bev,near,far):
        ring=half+notch+[(-u,v) for u,v in reversed(half)]
        k=len(ring)
        vs=[(x+s*q+u,y+q,z+v) for q in (near,far) for u,v in ring]
        fs=[tuple(range(k)),tuple(range(k,2*k))[::-1]]+[(a,a+k,(a+1)%k+k,(a+1)%k) for a in range(k)]
        o=mesh('Damper_%03d_%s'%(i+FIRST,tag),vs,fs,mat,'Dampers',bev,bev>0)
        bm=bmesh.new();bm.from_mesh(o.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]);bm.to_mesh(o.data);bm.free()
    # One block of felt at each end, and nothing between them.
    part('felt',half,notch,'damper felt',0,-l+.5,-l*.30)
    part('felt_far',half,notch,'damper felt',0,l*.30,l-.5)
    part('cloth',[(w+.12,9.3),(w+.12,7.9)],[],'damper cloth',0,-l-.12,-l*.28)
    part('cloth_far',[(w+.12,9.3),(w+.12,7.9)],[],'damper cloth',0,l*.28,l+.12)
    # From the side the top is a wave: a rounded nose at each end, and a soft S
    # from both of them up to a flat middle, where the wire is fixed.
    nose=14.6
    back=nose+min(14.,l*.48)
    turn=min(5.,l*.24)
    side=[(-l,9.3)]+[(-l+turn*(1-cos(t)),nose-turn*.75+turn*.75*sin(t)) for t in [k*pi/16 for k in range(8)]]
    start,stop=-l+turn,-l*.22
    for k in range(17):
        q=k/16
        side.append((start+(stop-start)*q,nose+(back-nose)*q*q*(3-2*q)))
    side+=[(-u,v) for u,v in reversed(side)]
    k=len(side)
    vs=[(x+s*q+u*w,y+q,z+v) for u in (-1,1) for q,v in side]
    fs=[tuple(range(k)),tuple(range(k,2*k))[::-1]]+[(a,a+k,(a+1)%k+k,(a+1)%k) for a in range(k)]
    o=mesh('Damper_%03d_head'%(i+FIRST),vs,fs,'damper lacquer','Dampers',1.1)
    bm=bmesh.new();bm.from_mesh(o.data);bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]);bm.to_mesh(o.data);bm.free()
for i,h in enumerate(layout['damper_heads']):damper(i,*h)
for label,seq in [('Bass saddle',runs[:SINGLES]),('Wound bridge',runs[SINGLES:WOUND]),('Long bridge',runs[WOUND:])]:
    for dz,w,h,mat in [(-34,31,32,'spruce'),(-12,27,17,'umber'),(-3.8,25,4.6,'graphite')]:
        if label=='Bass saddle' and mat=='graphite':
            mat='umber'
            w=16
        rail([(x,y,z+dz) for _,(x,y,z),_ in seq],w,h,mat,label)
    if label=='Long bridge':
        rail([(x,y+39,z-5) for _,(x,y,z),_ in seq],21,8,'felt',label)
for i,j in [(58,149),(188,255),(261,344),(356,438),(448,531)]:
    pts=[xy3(u,braid_y(u),870 if i<170 else 860.4) for u in range(i,j+1,2)]
    rail(pts,21,8,'felt','String braid')
# Separate polished bridge pins with winding tails and individual hitches.
for (nm,a,b,r,k),pin in zip(scale['wires'],scale['pins']):
    d=(V(b)-V(a)).normalized()
    head=V(b)-d*8
    for pt in (head,head+d*11):
        cyl(pt-V((1.15,0,8)),pt+V((.6,0,4.2)),1.12,'plated pin','Bridge pins',10,.38)
    if k<WOUND:
        coils=('Winding terminations','copper')
        first=len(batches[coils][1])
        for j in range(11):
            torus(V(a)+d*(44+j*1.26),d,r,.235,'copper','Winding terminations',10,5)
            torus(V(b)-d*(26+j*1.26),d,r,.21,'copper','Winding terminations',10,5)
        tag_wire(nm,coils,first)
    vx,vy,vz=pin
    spin(pin,Z,[(0,5.1),(.7,5.1),(1.2,4.3),(1.9,3.55)],'bronze','Pin bushings',14)
    torus((vx,vy,vz+1.2),Z,4,.46,'gold edge','Pin bushings',12,5)
    cyl((vx,vy,vz+28),(vx,vy,vz+28.45),2.1,'nickel','Pin bushings',9)
# Velvet braid, speaking bridges and the curved agraffe row sit in layers.
for a,b in BANKS:
    seq=runs[a:b]
    termination=[]; agraffe=[]
    for (x,y,z),(u,v,w),num in seq:
        d=(V((u,v,w))-V((x,y,z))).normalized()
        p=V((u,v,w))+d*(29 if a==0 else 53 if a==SINGLES else 45 if a==WOUND else 34)
        termination.append(p-V((0,0,7.3)))
        q=V((x,y,z))+d*12
        agraffe.append(q-V((0,0,6)))
        cuboid(q-V((0,0,3.3)),(10.8,8.8,4.9),'gold edge','Agraffes')
        cyl((q.x,q.y,845),(q.x,q.y,z-5),2.8,'fine brass','Agraffes',12)
    if a>=WOUND:
        rail(termination,15.2,7,'felt','Duplex felt')
        rail([p-V((0,0,7)) for p in termination],22,9,'plate','Duplex bearings')
    rail(agraffe,8,6,'bronze','Agraffes')
for i in (0,7,8,11,15,20,21,22,27,33,39,46,52,58,63,68,75,81,87):
    m=V(runs[i+MORE][1])
    cyl(m+V((0,0,1)),m+V((0,0,6)),2.35,'plated pin','Bridge pins',12,.75)
