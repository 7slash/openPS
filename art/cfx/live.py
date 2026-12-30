"""Export one piano for the live 3D view of the application. Run by studio.py:

    LIVE=piano  ... studio.py -- 8 open,front-open,front-shut 2080 64
    LIVE=action ... studio.py -- 8 front-open 2080 64

The cameras of the application never move. So the light on everything but the
black lacquer is computed here once, as each camera sees it, and stored with
the vertices. The application adds the fine grain, the moving parts and the
reflections of the lacquer. See `scene.rs` for the file format.
"""
import numpy as np
from thin import thinned
MIRROR=('ink','fallboard','trim')
# Longest edge in pixels, so that light and shadow have enough vertices.
only_action=os.environ['LIVE']=='action'
FINE=float(os.getenv('FINE','20' if only_action else '11'))
COARSE={'steel':40,'copper':40,'shadow':60,'satin':24,'ivory':22,'key side':26,'key front':26,'ebony pore':15,'brass':14,'gold edge':14}

def numbered():
    """The moving part that an object belongs to. The application moves each."""
    part={}
    for g,first in (('Lid',1),('Lid trim',1)):
        for o in collections[g].objects:part[o]=2 if o.name=='Front_leaf' else first
    for o in collections['Stay'].objects:
        if o.name not in ('Stick_socket','Prop_corbel') and not o.name.startswith('Stick hinge'):part[o]=3
    for i in range(3):part[objects['Pedal_%d'%i]]=4+i
    for o in S.objects:
        n=o.name
        if n.startswith(('Natural_','Lip_','Sharp_','Lever_','Post_')):part[o]=100+int(n[-3:])-FIRST
        elif n.startswith('Damper_') and n[7:10].isdigit():part[o]=200+int(n[7:10])-FIRST
        elif n[:-3] in ('Felt_','Staple_','Core_','Shank_'):part[o]=300+int(n[-3:])-FIRST
    return part

def gather(part,only=None):
    """All visible surfaces as triangles: corners, normals, materials, parts."""
    graph=bpy.context.evaluated_depsgraph_get()
    out=[];names=[]
    for o in list(S.objects):
        g=o.users_collection[0].name if o.users_collection else ''
        if only is not None and o not in only:continue
        if o.type!='MESH' or o.hide_render or collections[g].hide_render or g in ('Studio','Reflection cards'):continue
        e=o.evaluated_get(graph);m=e.to_mesh();m.calc_loop_triangles()
        k=len(m.loop_triangles)
        if k:
            co=np.empty(3*len(m.vertices),np.float32);m.vertices.foreach_get('co',co);co=co.reshape(-1,3)
            w=np.array(o.matrix_world);co=co@w[:3,:3].T+w[:3,3]
            v=np.empty(3*k,np.int32);m.loop_triangles.foreach_get('vertices',v)
            l=np.empty(3*k,np.int32);m.loop_triangles.foreach_get('loops',l)
            no=np.empty(3*len(m.loops),np.float32);m.corner_normals.foreach_get('vector',no)
            no=no.reshape(-1,3)[l]@w[:3,:3].T
            f=np.empty(k,np.int32);m.loop_triangles.foreach_get('polygon_index',f)
            s=np.empty(len(m.polygons),np.int32);m.polygons.foreach_get('material_index',s)
            slots=[]
            for slot in o.material_slots:
                if slot.material.name not in names:names.append(slot.material.name)
                slots.append(names.index(slot.material.name))
            mat=np.array(slots)[np.minimum(s[f],len(slots)-1)]
            # Which wire a face of the merged strings belongs to.
            own=np.full(k,part.get(o,0))
            if o in wire_owner:
                courses={w[0]:w[4] for w in scale['wires']}
                table=np.zeros(len(m.polygons),np.int32)
                for face,name in wire_owner[o].items():table[face]=400+courses[name]
                own=table[f]
            out.append((co[v].reshape(-1,3,3),no.reshape(-1,3,3),mat,own))
        e.to_mesh_clear()
    return [np.concatenate(a) for a in zip(*out)],names

WIDTH=4160 # pixels that the sizes below refer to
def eye_of(cam,ratio):
    """A 3x4 matrix to pixels, for a picture of the given height per width."""
    d=cam.data;f=d.lens/d.sensor_width*WIDTH
    m=np.array(cam.matrix_world.inverted())
    k=np.array([[f,0,-WIDTH/2],[0,-f,-WIDTH*ratio/2],[0,0,-1]])
    return k@m[:3]
def seen_by(eye,p):
    q=p@eye[:,:3].T+eye[:,3]
    return q[...,:2]/q[...,2:],1/q[...,2]

def turned(m,p):return p@np.array(m)[:3,:3].T+np.array(m)[:3,3]
def lid_places(tri,part):
    """The lid, its front leaf and the stay in all their positions."""
    for leaf,a in [(leaf,0) for leaf in (180,150,120,90,60,30)]+[(0,a) for a in (0,10,20,32)]:
        hinge=around(pivot,Matrix.Rotation(radians(32-a),4,'Y'))
        fold=around((0,.610,1.0315),Matrix.Rotation(radians(leaf),4,'X'))
        t=turned(hinge,tri);two=part==2
        t[two]=turned(fold,t[two])
        yield t

def flip(t):
    slope=radians(32);n=np.array([-sin(slope),0,cos(slope)])
    d=n@(np.array(lidpt(1272,820,-6))*.001)+.006
    side=t@n-d
    out=t-2*side[...,None]*n
    out[(side>-.001).any(1)]=(0,-100,0) # behind the camera
    return out

def cull(tri,part,eye,ratio,at):
    """Drop what the camera never sees, wherever the moving parts are."""
    import ctypes,subprocess
    lib=work/('visible-%d.dll'%os.getpid())
    if 'visible' not in globals():
        subprocess.run(['rustc','-O','--edition','2024','--crate-type','cdylib','-o',str(lib),str(src/'visible.rs')],check=True)
        globals()['visible']=ctypes.CDLL(str(lib)).visible
    f=visible
    still=np.flatnonzero((part==0)|(part>=400))
    keep=np.zeros(len(tri),bool)
    scale_up=2
    def look(job):
        shift,flipped=job;t=tri[still]
        if flipped:t=flip(t)
        xy,z=seen_by(eye,t)
        p=np.concatenate([xy*scale_up+np.array(shift),z[...,None]],-1).astype(np.float32)
        seen=np.zeros(len(still),np.uint8)
        f(p.ctypes.data_as(ctypes.c_void_p),*map(ctypes.c_size_t,(len(still),WIDTH*scale_up,round(WIDTH*ratio*scale_up))),seen.ctypes.data_as(ctypes.c_void_p))
        return seen>0
    # The underside of the open lid reflects the inside to the side camera.
    jobs=[((0,0),0),((.5,.25),0),((.25,.6),0)]
    if ratio<1 and not only_action:jobs+=[((0,0),1),((.5,.5),1)]
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(3) as pool:
        for seen in pool.map(look,jobs):keep[still[seen]]=True
    # The lid turns over. The others keep their direction, more or less.
    face=np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0])
    long=np.linalg.norm(face,axis=1)+1e-20
    def facing(at,tri=tri,face=face):
        ray=at-tri[:,0]
        return (face*ray).sum(1)/long/np.linalg.norm(ray,axis=1)>-.06
    moving=(part>0)&(part<400)
    ok=facing(np.array(at))
    ok|=facing(np.array([at[0],.354-at[1],at[2]]))&(part>=100)&(part<200)
    lid=np.flatnonzero((part>0)&(part<4));turn=np.zeros(len(lid),bool)
    for t in lid_places(tri[lid],part[lid]):
        n=np.cross(t[:,1]-t[:,0],t[:,2]-t[:,0]);ray=np.array(at)-t[:,0]
        turn|=(n*ray).sum(1)/long[lid]/np.linalg.norm(ray,axis=1)>-.06
    ok[lid]=turn|(part[lid]==3)
    keep|=moving&ok
    return keep

def refine(tri,normal,mat,part,names,eye,times=1,most=None):
    """Split edges in the middle until each is short in the picture. An edge
    is split in both of its triangles, so that no cracks open."""
    limit=np.array([(20. if only_action else 34.) if n in MIRROR else COARSE.get(n,FINE)*times for n in names])
    for _ in range(12 if most is None else 1):
        xy,_=seen_by(eye,tri)
        size=np.linalg.norm(xy-np.roll(xy,-1,1),axis=2) # edges 01, 12, 20
        cut=size>(limit[mat] if most is None else most)[:,None]
        if not cut.any():break
        some=cut.any(1);out=[(tri[~some],normal[~some],mat[~some],part[~some])]
        for code in range(1,8):
            flags=[bool(code>>k&1) for k in range(3)]
            hit=(cut==flags).all(1)
            if not hit.any():continue
            t,n,m,p=tri[hit],normal[hit],mat[hit],part[hit]
            def corner(a):return t[:,a],n[:,a]
            def middle(a,b):
                q=n[:,a]+n[:,b];return (t[:,a]+t[:,b])/2,q/(np.linalg.norm(q,axis=1,keepdims=True)+1e-9)
            if code==7:
                a,b,c=map(corner,range(3));x,y,z=middle(0,1),middle(1,2),middle(2,0)
                new=[(a,x,z),(x,b,y),(z,y,c),(x,y,z)]
            elif sum(flags)==1:
                k=flags.index(True);a,b,c=corner(k),corner((k+1)%3),corner((k+2)%3);x=middle(k,(k+1)%3)
                new=[(a,x,c),(x,b,c)]
            else:
                k=flags.index(False) # the whole edge runs from a to b
                a,b,c=corner(k),corner((k+1)%3),corner((k+2)%3);x,y=middle((k+1)%3,(k+2)%3),middle((k+2)%3,k)
                new=[(a,b,x),(a,x,y),(y,x,c)]
            for f in new:out.append((np.stack([q[0] for q in f],1),np.stack([q[1] for q in f],1),m,p))
        tri,normal,mat,part=[np.concatenate(q) for q in zip(*out)]
    return tri,normal,mat,part

def plain_materials():
    """The mean colour in place of the grain. The application draws the grain."""
    for m in bpy.data.materials:
        if not m.use_nodes:continue
        nd=m.node_tree.nodes;bs=nd.get('Principled BSDF')
        if not bs:continue
        for l in list(bs.inputs['Normal'].links):m.node_tree.links.remove(l)
        base=bs.inputs['Base Color']
        ramp=[n for n in nd if n.type=='VALTORGB' and any(l.to_node==bs for l in n.outputs[0].links)]
        if ramp:
            a,b=[ramp[0].color_ramp.elements[i].color for i in (0,1)]
            for l in list(base.links):m.node_tree.links.remove(l)
            base.default_value=[(x+y)/2 for x,y in zip(a,b)]

def joined(tri,normal,mat,names,which,label,shrink=0):
    keep=np.flatnonzero(which);t=tri[keep];n=len(t)
    t=t+shrink*(t.mean(1,keepdims=True)-t)
    m=bpy.data.meshes.new(label)
    m.vertices.add(3*n);m.vertices.foreach_set('co',t.astype(np.float32).ravel())
    m.loops.add(3*n);m.loops.foreach_set('vertex_index',np.arange(3*n,dtype=np.int32))
    m.polygons.add(n);m.polygons.foreach_set('loop_start',np.arange(0,3*n,3,dtype=np.int32))
    for name in names:m.materials.append(bpy.data.materials[name])
    m.polygons.foreach_set('material_index',mat[keep].astype(np.int32))
    m.polygons.foreach_set('use_smooth',np.ones(n,bool))
    m.update();m.normals_split_custom_set(normal[keep].reshape(-1,3).tolist())
    o=bpy.data.objects.new(label,m);S.collection.objects.link(o)
    return o,keep

def bake(o,cam,file):
    S.camera=cam;bpy.context.view_layer.update()
    m=o.data
    if 'light' in m.color_attributes:m.color_attributes.remove(m.color_attributes['light'])
    a=m.color_attributes.new('light','FLOAT_COLOR','CORNER');m.color_attributes.active_color=a
    for x in S.objects:x.select_set(False)
    o.select_set(True);bpy.context.view_layer.objects.active=o
    b=S.render.bake;b.target='VERTEX_COLORS';b.view_from='ACTIVE_CAMERA';b.use_clear=True;b.margin=0
    started=time.time()
    bpy.ops.object.bake(type='COMBINED')
    c=np.empty(4*len(m.loops),np.float32);m.color_attributes['light'].data.foreach_get('color',c)
    print('Bake',file,len(m.loops)//3,'triangles',round(time.time()-started),'s',flush=True)
    return c.reshape(-1,4)[:,:3]

def studio_lights():
    """Whatever the lacquer reflects: a frame, its brightness and its colour."""
    out=[]
    for o in S.objects:
        if o.hide_render or not o.visible_glossy:continue
        m=o.matrix_world;g=o.users_collection[0].name if o.users_collection else ''
        if g=='Reflection cards':
            nodes=o.data.materials[0].node_tree.nodes
            ramp=next(n for n in nodes if n.type=='VALTORGB').color_ramp.elements
            power=next(n for n in nodes if n.type=='EMISSION').inputs[1].default_value
            half=[max(abs(v.co[k]) for v in o.data.vertices) for k in (0,2)]
            axes=[m.col[0].xyz.normalized()*half[0],m.col[2].xyz.normalized()*half[1]]
            stops=[(e.position,e.color[2]*power) for e in ramp];two=True;tint=(.92,.956,1)
        elif o.type=='LIGHT' and o.data.type=='AREA':
            d=o.data;half=(d.size/2,d.size_y/2)
            axes=[m.col[k].xyz.normalized()*half[k] for k in (0,1)]
            stops=[(0,d.energy/(4*half[0]*half[1])/pi/pi),(1,d.energy/(4*half[0]*half[1])/pi/pi)];two=False;tint=d.color
        else:continue
        out.append(dict(name=o.name,at=tuple(m.translation),u=tuple(axes[0]),v=tuple(axes[1]),two=two,tint=tuple(tint),
                        stops=[tuple(e) for e in stops]))
    return out

def hidden_studio(tri,normal,at,everything):
    """How much of the studio the lacquer sees: 0 where the ray of the camera
    ends at another part of the piano."""
    from mathutils.bvhtree import BVHTree
    tree=BVHTree.FromPolygons(everything.reshape(-1,3).tolist(),np.arange(3*len(everything)).reshape(-1,3).tolist())
    t=tri+.15*(tri.mean(1,keepdims=True)-tri);p=t.reshape(-1,3);n=normal.reshape(-1,3)
    ray=p-np.array(at);ray/=np.linalg.norm(ray,axis=1,keepdims=True)
    n=np.where((n*ray).sum(1,keepdims=True)>0,-n,n)
    out=ray-2*(n*ray).sum(1,keepdims=True)*n;start=p+n*.0006
    free=np.array([tree.ray_cast(a,b)[0] is None for a,b in zip(start.tolist(),out.tolist())],np.float32)
    return free.reshape(-1,3)

def export(tri,normal,mat,own,names,cam,ratio,label,lights):
    eye=eye_of(cam,ratio)
    shadow=[]
    for times in (8,2.6,1,None):
        keep=cull(tri,own,eye,ratio,cam.matrix_world.translation)
        print(round(time.process_time()),label,'visible',keep.sum(),'of',len(keep),flush=True)
        shadow.append((tri[~keep],normal[~keep],mat[~keep]))
        tri,normal,mat,own=tri[keep],normal[keep],mat[keep],own[keep]
        if times==8:
            # Bevels narrower than a pixel become an edge.
            fixed=((own>0)&(own<8))|(own>=400)|np.isin(mat,[i for i,n in enumerate(names) if n in MIRROR])
            tri=thinned(tri,own,eye,fixed,1.3)
            keep=np.linalg.norm(np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0]),axis=1)>1e-12
            tri,normal,mat,own=tri[keep],normal[keep],mat[keep],own[keep]
        if times:tri,normal,mat,own=refine(tri,normal,mat,own,names,eye,times)
    # The rest of the piano still casts its shadows.
    a,b,c=map(np.concatenate,zip(*shadow))
    # Where a reflection of the studio ends, the lacquer needs small triangles.
    solid=np.concatenate([a,tri]);at=cam.matrix_world.translation
    shiny=np.array([n in MIRROR for n in names])
    for _ in range(4):
        limit=np.full(len(tri),1e9);k=np.flatnonzero(shiny[mat])
        free=hidden_studio(tri[k],normal[k],at,solid)
        limit[k[free.min(1)<free.max(1)]]=5.
        tri,normal,mat,own=refine(tri,normal,mat,own,names,eye,1,limit)
    rest,_=joined(a,b,c,names,np.ones(len(a),bool),'Rest')
    mirror=np.isin(mat,[i for i,n in enumerate(names) if n in MIRROR])
    print(label,'triangles',len(tri),'without',mirror.sum(),'mirrors',flush=True)
    light=np.zeros((len(tri),3,3),np.float32)
    # What the lacquer reflects of the piano itself. The application adds
    # the lamps and the cards wherever nothing is in their way.
    lamps=[x for x in S.objects if x.visible_glossy and (x.type=='LIGHT' or x.users_collection and x.users_collection[0].name=='Reflection cards')]
    sky=W.inputs[1].default_value
    shine,keep=joined(tri,normal,mat,names,mirror,'Lacquer',.15)
    o,other=joined(tri,normal,mat,names,~mirror,'Baked surfaces',float(os.getenv('SHRINK','.2')))
    for x in lamps:x.visible_glossy=False
    W.inputs[1].default_value=0
    light[keep]=bake(shine,cam,label+' lacquer').reshape(-1,3,3)
    for x in lamps:x.visible_glossy=True
    W.inputs[1].default_value=sky
    light[other]=bake(o,cam,label).reshape(-1,3,3)
    free=np.ones((len(tri),3),np.float32)
    free[keep]=hidden_studio(tri[keep],normal[keep],at,solid)
    print(label,'lacquer sees the studio',free[keep].mean(),flush=True)
    for x in (o,rest,shine):bpy.data.objects.remove(x)
    if not only_action and stowed:
        t,n,m,p=stowed;m=np.full(len(m),names.index('ink'))
        tri,normal,mat,own=[np.concatenate(v) for v in ((tri,t),(normal,n),(mat,m),(own,p))]
        light=np.concatenate([light,np.zeros((len(t),3,3),np.float32)]);free=np.concatenate([free,np.ones((len(t),3),np.float32)])
    label=os.getenv('TAG','')+label
    np.savez(work/(label+'.npz'),tri=tri.astype(np.float32),normal=normal.astype(np.float32),mat=mat.astype(np.uint8),part=own.astype(np.int16),light=light,free=free)
    (work/(label+'.json')).write_text(json.dumps(dict(names=names,eye=eye.tolist(),ratio=ratio,at=tuple(cam.matrix_world.translation),lights=lights,
        pivot=tuple(pivot),stay=[tuple(v) for v in STAY],lid_end=[tuple(lidpt(1272,820,-6,a)*.001) for a in range(33)],legs=layout['legs'],
        axles=[tuple(h[1]) for h in parts['hammers']] if only_action else [],
        wires=[(k,[(tuple(a),tuple(b),q) for a,b,q in wire_paths[n]]) for n,_,_,_,k in scale['wires']],
        keys=layout['keys'],first=FIRST,span=KEYBOARD))) 
    print('Wrote',label,flush=True)

S.cycles.samples=spp;S.cycles.use_adaptive_sampling=False;S.cycles.use_denoising=False
S.cycles.sample_clamp_indirect=3.
def tone_curve():
    """The view transform of Blender as a table, from log2 light to sRGB."""
    n=33;lo,hi=-10.,5.5
    v=2.**np.linspace(lo,hi,n)
    grid=np.stack(np.meshgrid(v,v,v,indexing='ij'),-1)[...,::-1] # red runs fastest
    im=bpy.data.images.new('grid',n*n,n,float_buffer=True,is_data=False)
    im.colorspace_settings.name='Linear Rec.709'
    px=np.ones((n*n*n,4),np.float32);px[:,:3]=grid.reshape(-1,3);im.pixels.foreach_set(px.ravel());im.update()
    S.render.image_settings.file_format='PNG';S.render.image_settings.color_mode='RGB';S.render.image_settings.color_depth='16'
    im.save_render(str(work/'tone.png'),scene=S)
    back=bpy.data.images.load(str(work/'tone.png'));back.colorspace_settings.name='Non-Color'
    q=np.empty(n*n*n*back.channels,np.float32);back.pixels.foreach_get(q)
    q=q.reshape(-1,back.channels)[:,:3]
    (work/'tone.lut').write_bytes((q*255+.5).astype(np.uint8).tobytes())
    print('Tone',q[0],q[-1],q[n*n*17+n*17+17],flush=True)
tone_curve()
if only_action:
    os.environ['MOTION']='none'
    exec((src/'motion.py').read_text())
    parts,cam=action_camera()
    # Built where they touch the strings. They rest below.
    for h in parts['hammers']:
        turn=around(h[1],Matrix.Rotation(-math.asin(46/128),4,'X'))
        for o in h[0]:o.matrix_world=turn@o.matrix_world
    bpy.context.view_layer.update()
    shots=[('action',cam,395/650,[studio_lights()])]
else:
    silks=[o for o in collections['Reflection cards'].objects if o.name in ('Slip edge','Crown edge','Lower lip','Rail return') or o.name.startswith('Cheek line')]
    shots=[]
    pose('front-shut');shut=studio_lights()
    # The shelf of the music desk closes the gap in front of the lid. It is
    # part 7 and only there while the lid is shut.
    shelf=[o for o in collections['Music_desk'].objects if o.type=='MESH' and not o.hide_render]
    stowed=gather({o:7 for o in shelf},shelf)[0] if shelf else None
    print('Stowed',[o.name for o in shelf],flush=True)
    pose('front-open');shots.append(('front',front,1.3,[studio_lights(),shut]))
    pose('open')
    for o in silks:o.hide_render=True
    shots.append(('side',side,395/650,[studio_lights()]))
    if 'Horizon sheen' in objects:
        for n in ('Spine return','Shoulder return','Horizon sheen'):objects[n].visible_glossy=False
part=numbered();(tri,normal,mat,own),names=gather(part)
plain_materials()
for o in list(S.objects):
    g=o.users_collection[0].name if o.users_collection else ''
    if o.type=='MESH' and g not in ('Studio','Reflection cards'):o.hide_render=o.hide_viewport=True
for label,cam,ratio,lights in shots:
    if label not in os.getenv('SHOTS',label):continue
    if not only_action:
        for o in silks:o.hide_render=label=='side'
    export(tri,normal,mat,own,names,cam,ratio,label,lights)
