"""Blend the ribs into the pin field without seams across the crowns.

The four end sections in drawing.py are straight chords in the web plan.
Keep the corresponding edge vertices when sweeping the return downwards.
The centre profile of the bass return falls away between the shoulders.
"""

def seams(loop):
    result={}
    for stem in layout['heels']:
        i=next(i for i,v in enumerate(loop)
               if abs(v.y-stem['y'])<.001 and abs(v.x-stem['left'])<.001)
        assert abs(loop[(i+1)%len(loop)].x-stem['right'])<.001
        result[i]=stem
    return result


def sweep_return(verts,faces,section,left,right,stem):
    # Split just the adjacent top triangle so its edge can share vertices
    # with the transverse flute. Keep a single watertight upper frame.
    bass=stem['name']=='Bass'
    n=64 if bass else 1
    i,j=left[-1],right[-1]
    fractions=[2*k/n-1 for k in range(1,n)]
    between=[]
    if fractions:
        f=next(f for f in faces if i in f and j in f)
        k=next(p for p in f if p!=i and p!=j)
        assert len(f)==3 and f[(f.index(i)+1)%3]==j
        faces.remove(f)
        for s in fractions:
            between.append(len(verts))
            verts.append(verts[i].lerp(verts[j],.5+.5*s))
        for a,b in zip([i]+between,between+[j]):faces.append((a,b,k))

    last=left+between+right[::-1]
    count=88 if bass else 54
    for row in range(1,count+1):
        t=row/count
        x,y,r,base,crown=flared_section(stem,t)
        def side(sign):
            # Ease the lower roll as the two surfaces meet the pin field.
            def height(z):
                return base+(z-916) if z<930 else crown+(z-953.015)
            return [(x+sign*(r-d),y,height(z)) for d,z in section]
        flute_pts=[(x+s*(r-6.7),y,crown-flute(stem,t,s)) for s in fractions]
        ring=side(-1)+flute_pts+side(1)[::-1]
        this=list(range(len(verts),len(verts)+len(ring)))
        verts.extend(map(V,ring))
        for a,b,c,d in zip(last[-1:]+last[:-1],this[-1:]+this[:-1],this,last):
            faces.append((a,b,c,d))
        last=this
    faces.append(tuple(reversed(last)))

def drill_heels(o):
    """Cut the five through-bolts, including both legs of the bass fork."""
    v=[];f=[];n=36
    for u,w in layout['seats'][:-1]:
        x,y=xy(u,w)
        j=len(v)
        v.extend((x+5.2*cos(i*2*pi/n),y+5.2*sin(i*2*pi/n),z)
                 for z in (845,903) for i in range(n))
        f.extend((j+i,j+(i+1)%n,j+n+(i+1)%n,j+n+i) for i in range(n))
        f.extend([tuple(reversed(range(j,j+n))),tuple(range(j+n,j+2*n))])
    cutter=mesh('Clearance tool',v,f,'plate','Harp')
    boolean=o.modifiers.new('Hold down bores','BOOLEAN')
    boolean.operation='DIFFERENCE'
    boolean.solver='EXACT'
    boolean.object=cutter
    deps=bpy.context.evaluated_depsgraph_get()
    result=bpy.data.meshes.new_from_object(o.evaluated_get(deps))
    o.modifiers.remove(boolean)
    old=o.data
    o.data=result
    bpy.data.meshes.remove(old)
    bpy.data.objects.remove(cutter,do_unlink=True)
    bm=bmesh.new()
    bm.from_mesh(result)
    assert all(e.is_manifold and e.is_contiguous for e in bm.edges)
    # The closed surface has three large eyes and five new through-bores.
    assert len(bm.verts)-len(bm.edges)+len(bm.faces)==2-2*8
    bm.free()
