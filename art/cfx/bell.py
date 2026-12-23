"""Sloping buttresses where the long braces arrive at the bell."""

def survey(x,y):
    v=990-y/SY
    return x/SX+294-.0103*(940-v),v

def bell_sections(u,v):
    # The underside clears the wire plane further into the turn than the
    # crown. A short runout at the ends leaves a rounded land for each pin.
    if u>405 and 683<v<778:
        return ease((732-v)/44),ease((704-v)/10),84
    if 337<u<376 and 601<v<782:
        return ease((669-v)/55),ease((632-v)/12),84
    if u>233 and v<515:
        return ease((425-v)/143),ease((386-v)/47),76
    if v<185:
        # Each arm has its own arrival at the curved outside rim.
        end=69 if u<114 else 44
        # Carry the foot past the inner roll. Let the arch rise gradually
        # from the bell plane, with its crown still below the outer lip.
        return ease((end+88-v)/88),ease((end+70-v)/40),76
    return 0,0,0

def blend_bell(o):
    bm=bmesh.new()
    bm.from_mesh(o.data)
    # Split the long edges only across the portions which turn down. Merely
    # lowering the ends would leave a long planar triangle across each curve.
    for start,stop,step in [(689,770,3),(615,689,4),(285,454,6),(40,200,2)]:
        for v in range(start,stop,step):
            y=xy(0,v)[1]*.001
            geom=[e for e in bm.edges if min(e.verts[0].co.y,e.verts[1].co.y)<=y<=max(e.verts[0].co.y,e.verts[1].co.y)]
            faces={f for e in geom for f in e.link_faces}
            cut={e for f in faces for e in f.edges}
            points={p for e in cut for p in e.verts}
            bmesh.ops.bisect_plane(bm,geom=[*faces,*cut,*points],dist=.0000003,
                                   plane_co=(0,y,0),plane_no=(0,1,0))
    # Transverse divisions allow the suspended bridge across the fork to
    # sit below both crests and flare into their inner walls.
    for u in range(96,146):
        x=xy(u,161)[0]*.001
        edges=[e for e in bm.edges if e.verts[0].co.y>2.12 and
               min(e.verts[0].co.x,e.verts[1].co.x)<=x<=max(e.verts[0].co.x,e.verts[1].co.x)]
        faces={f for e in edges for f in e.link_faces}
        cut={e for f in faces for e in f.edges}
        points={p for e in cut for p in e.verts}
        bmesh.ops.bisect_plane(bm,geom=[*faces,*cut,*points],dist=.0000003,
                               plane_co=(x,0,0),plane_no=(1,0,0))
    for p in bm.verts:
        x,y,z=p.co*1000
        u,v=survey(x,y)
        top,bottom,drop=bell_sections(u,v)
        if 120<v<215 and 83<u<159:
            l=96+.23*(v-150)
            r=145-.167*(v-150)
            cove=ease((u-l)/11)*ease((r-u)/10)*ease((v-120)/26)*ease((215-v)/32)
            z-=(9 if z<930 else 29)*cove
        if not drop:
            p.co.z=z*.001
            continue
        # Allow the heavy heel to nest in the lower plate. Maintain at
        # least twelve millimetres through the crown roll at the lip.
        lower=min(854+62*(1-bottom),916-max(0,drop*top-22))
        if v<185:
            lower-=2.4*bottom
        p.co.z=(z-(916-lower if z<930 else drop*top))*.001
        if drop==84:
            centre=449.4-(v-688)*.05 if u>405 else 356.4-(v-614)*.03
            p.co.x+=(u-centre)*SX*.001*bottom*(.26+.5*(z<930))
    bm.normal_update()
    issues=[tuple(e.verts[0].co) for e in bm.edges if not e.is_manifold or not e.is_contiguous]
    assert not issues,issues[:6]
    assert len(bm.verts)-len(bm.edges)+len(bm.faces)==-2
    print('Closed casting',len(bm.verts),'vertices,',len(bm.faces),'faces, two eyes and open tail',flush=True)
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()

def arch_stay():
    """The small intermediate rib terminates just above the red braid."""
    objects['Short_stay'].hide_render=True
    v=[];faces=[];n=25
    for i in range(n+1):
        t=i/n
        x,y=xy(256.85+1.45*t,805.3+37.7*t)
        w=3.8+1.1*t+4.25*(1-ease(t/.23))
        top=883+69*(1-ease(t)**.56)
        base=854+7*(1-ease(t/.35))
        for dx,z in [(-w,base), (w,base), (w,top-3.1), (w-.6,top-1.2),
                     (w-2,top),(-w+2,top),(-w+.6,top-1.2),(-w,top-3.1)]:
            v.append((x+dx,y,z))
        if i:
            for j in range(8):
                a=(i-1)*8+j;b=(i-1)*8+(j+1)%8
                faces.append((a,b,b+8,a+8))
    faces.append(tuple(range(7,-1,-1)))
    faces.append(tuple(range(8*n,8*n+8)))
    mesh('Intermediate stay',v,faces,'plate','Bearing piers',.75)
