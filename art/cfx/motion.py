"""Frames for the moving lid and for the exposed action. Run by studio.py:

    MOTION=test   ... studio.py -- 8 front-open 1600 24     (VIEW=action)
    MOTION=lid    ... studio.py -- 8 front-open 900 20     (or open)
    MOTION=action ... studio.py -- 8 front-open 2400 64
    MOTION=keys   ... studio.py -- 8 front-open 2080 48     (or open; VIEW=action)
    MOTION=pads   ... studio.py -- 8 open,half 4160 48     (or front-open,front-half)
    MOTION=pads VIEW=action ... studio.py -- 8 front-open 2080 48

The lid frames unfold the front leaf, then raise the lid. The action view is
a cutaway: the fallboard, pin block and iron frame are left out. Every key,
hammer and damper takes the same position in one frame, and the application
picks the frame for each note by itself.
"""
only=[int(x) for x in os.environ['ONLY'].split(',')] if os.getenv('ONLY') else None
S.cycles.adaptive_threshold=float(os.getenv('NOISE','.02'))
S.cycles.adaptive_min_samples=8

def still(path):
    S.render.filepath=str(path)
    started=time.time()
    bpy.ops.render.render(write_still=True)
    print('Frame',path.name,round(time.time()-started),'s',flush=True)

# (leaf angle from its open position, lid angle)
lid_path=[(leaf,0) for leaf in (157,134,111,88,65,42,20)]+\
         [(0,a) for a in (0,2.2,4.4,6.6,8.8,10.9,13, 17,19.2,21.4,23.6,25.8,28,30)]
def lid_pose(name,leaf,a):
    pose(name)
    hinge=around(pivot,Matrix.Rotation(radians(32-a),4,'Y'))
    fold=around((0,.610,1.0315),Matrix.Rotation(radians(leaf),4,'X'))
    for g in ('Lid','Lid trim','Stay'):
        for o in collections[g].objects:
            if g!='Stay':
                o.matrix_world=hinge@orig[o]
                if o.name=='Front_leaf' or o.name in leaf_trim:
                    o.matrix_world=fold@o.matrix_world
            elif o.name not in ('Stick_socket','Prop_corbel') and not o.name.startswith('Stick hinge'):
                bottom=STAY[0];before=STAY[1]-bottom
                after=lidpt(1272,820,-6,a)*.001-bottom
                rot=before.rotation_difference(after).to_matrix().to_4x4()
                o.matrix_world=around(bottom,rot@Matrix.Scale(after.length/before.length,4))@orig[o]
    bpy.context.view_layer.update()
leaf_trim=()

def lid_frames(name):
    for i,(leaf,a) in enumerate(lid_path):
        if only and i not in only:continue
        lid_pose(name,leaf,a)
        still(dest/('lid-%s-%02d.png'%('front' if name.startswith('front') else 'side',i)))

# The cutaway has a narrower case than the piano. Its strings start right behind
# their keys, so that the levers stay straight. See squeeze.py.
NARROW=.91
def narrow_case():
    own=('Natural_','Sharp_','Lip_')
    inner,outer=KEYBOARD*.001+.0025,.712+WIDER*.001
    for o in list(S.objects):
        g=o.users_collection[0].name if o.users_collection else ''
        if o.type!='MESH' or o.name.startswith(own) or g=='Reflection cards':continue
        back=o.matrix_world.inverted()
        cs=[(o.matrix_world@V(c)).y for c in o.bound_box]
        corner=max(cs)<.24 and min(cs)>-.01
        if o.data.users>1:o.data=o.data.copy()
        for v in o.data.vertices:
            p=o.matrix_world@v.co;a=abs(p.x)
            if corner and inner<a<=outer:a=inner+(a-inner)*(outer*NARROW-inner)/(outer-inner)
            elif not corner or a>outer:a*=NARROW
            p.x=math.copysign(a,p.x);v.co=back@p
        o.data.update()
    for p,q,_ in runs:p[0]*=NARROW;q[0]*=NARROW
    for w in scale['wires']:w[1][0]*=NARROW;w[2][0]*=NARROW
    for h in layout['damper_heads']:h[0]*=NARROW;h[3]*=NARROW
    for pieces in wire_paths.values():
        pieces[:]=[(V((a.x*NARROW,a.y,a.z)),V((b.x*NARROW,b.y,b.z)),q) for a,b,q in pieces]
    bpy.context.view_layer.update()

STEPS=7
def action_scene():
    narrow_case()
    shader('hammer felt',(.68,.585,.44),.93)
    shader('red cloth',(.20,.004,.010),.9)
    shader('green felt',(.002,.055,.014),.95)
    shader('aluminium',(.62,.66,.72),.40,.93)
    shader('bracket',(.30,.24,.075),.42,.65,.2)
    grain('maple',(.24,.10,.042),(.36,.175,.082),(90,6,90),.4,.12)
    grain('key wood',(.30,.145,.065),(.43,.235,.118),(420,3,60),.45,.08)
    grain('rail wood',(.42,.215,.09),(.54,.30,.14),(4,90,90),.36,.2)
    grain('beech',(.17,.075,.036),(.26,.125,.063),(5,160,160),.42,.1)
    # Leave out what covers the action from the player's side.
    hidden=('Fallboard','Fallboard_crown','Fallboard_bead','Action_chest','Key_shadow','Key_felt',
            'Soundboard','Belly','Desk_shelf','Keybed_top','Key_front','Key_slip')
    gone=('Harp','Tuning pins','Pin bushings','Agraffes','Duplex felt','Duplex bearings',
          'Music_desk','Lid','Lid trim','Stay','String braid','Crown washers','Cast seats','Port throats',
          'Plate','Pinblock','Lettering','Nameplate','Winding terminations','Hinges','Lyre','Lyre details','Damper heads')
    for o in list(S.objects):
        g=o.users_collection[0].name if o.users_collection else ''
        plate=any(m.material and m.material.name in ('plate','gold edge','bronze','cast shade','sheltered spruce','fine brass') for m in o.material_slots) and g not in ('Casters',)
        if o.type=='MESH' and (o.name in hidden or g in gone or plate or 'letter' in o.name.lower() or 'SEVEN' in o.name):
            o.hide_render=o.hide_viewport=True
    # Whatever still spans the instrument between the keys and the strings.
    for o in list(S.objects):
        if o.type!='MESH' or o.hide_render or o.users_collection[0].name=='Dampers':continue
        cs=[o.matrix_world@V(c) for c in o.bound_box]
        lo=[min(c[k] for c in cs) for k in range(3)];hi=[max(c[k] for c in cs) for k in range(3)]
        if lo[1]>.1 and hi[1]<.62 and lo[2]>.735:
            print('Cut',o.name,o.users_collection[0].name,flush=True)
            o.hide_render=o.hide_viewport=True
    board=objects['Soundboard'];board.hide_render=board.hide_viewport=False
    bm=bmesh.new();bm.from_mesh(board.data)
    cut=bmesh.ops.bisect_plane(bm,geom=bm.verts[:]+bm.edges[:]+bm.faces[:],plane_co=(0,.735,0),plane_no=(0,1,0),clear_inner=True)
    bmesh.ops.holes_fill(bm,edges=[e for e in cut['geom_cut'] if isinstance(e,bmesh.types.BMEdge)])
    bm.to_mesh(board.data);bm.free()
    parts=dict(keys=[],hammers=[],dampers=[])
    keyspots=dict((m,x) for m,x in layout['keys'])
    for m in range(FIRST,109):
        names=['Sharp_%03d'%m] if m%12 in (1,3,6,8,10) else ['Natural_%03d'%m,'Lip_%03d'%m]
        x=keyspots[m]
        i=m-FIRST
        (sx,sy,sz),(bx,by,_),_=runs[i]
        slope=(bx-sx)/(by-sy)
        length=by-sy
        strike=sy+length/8.2
        if i<len(layout['damper_heads']):
            _,dy,_,_,_,half_len=layout['damper_heads'][i]
            strike=min(strike,dy-half_len-17)
        else:strike=min(strike,sy+26)
        hx=sx+slope*(strike-sy)
        # The lever fans out from its key to its strings.
        # Neighbours share the space between them and never touch.
        a=max((keyspots.get(m-1,x-14)+x)/2,x-9.2)+.55;b=min((keyspots.get(m+1,x+14)+x)/2,x+9.2)-.55
        pts=[(a,174.5),(b,174.5),(b,250),(hx+6.1,455),(hx-6.1,455),(a,250)]
        v=[(px,py,z) for z in (711,734) for px,py in pts]
        n=len(pts)
        f=[tuple(range(n))[::-1],tuple(range(n,2*n))]+[(k,(k+1)%n,(k+1)%n+n,k+n) for k in range(n)]
        lever=mesh('Lever_%03d'%m,v,f,'key wood','Action',.6)
        parts['keys'].append([objects[q] for q in names]+[lever])
        # On the balance rail: a block with two cloth bushings and the pin.
        mid=(a+b)/2
        block=[(-21,733.4),(-17,739.5),(-13,741),(13,741),(17,739.5),(21,733.4)]
        bx0,bx1=a+.5,b-.5
        n=len(block)
        v=[(px,265+py,pz) for px in (bx0,bx1) for py,pz in block]
        f=[tuple(range(n)),tuple(range(n,2*n))[::-1]]+[(k,k+n,(k+1)%n+n,(k+1)%n) for k in range(n)]
        parts['keys'][-1].append(mesh('Lever_block_%03d'%m,v,f,'key wood','Action',.8))
        for q,py in enumerate((256,274)):
            parts['keys'][-1].append(box('Lever_cloth_%d_%03d'%(q,m),(mid,py,741),(4.6,6.5,1.1),'red cloth',.3,'Action'))
        # Capstan and wippen, seen between the levers and the action rail.
        batches.clear()
        cyl((hx,447,733),(hx,447,744),3.3,'brass','Post',14)
        for (g,mat),(vv,ff) in batches.items():
            parts['keys'][-1].append(mesh('Post_screw_%03d'%m,vv,ff,mat,'Action',0,True))
        batches.clear()
        parts['keys'][-1].append(box('Post_%03d'%m,(hx,447,763),(9.6,15,37),'maple',1.2,'Action'))
        parts['keys'][-1].append(box('Post_foot_%03d'%m,(hx,444,747),(7,19,5),'red cloth',.8,'Action'))
        # Head: rounded felt over a wooden moulding. Drawn in the struck
        # position, the crown touching the strings.
        size=1-.26*i/(KEYS-1)
        top=sz-1.1
        def solid(name,profile,width,mat,bev):
            k=len(profile)
            v=[(hx+s*width/2,strike+py*size,top+pz*size) for s in (-1,1) for py,pz in profile]
            f=[tuple(range(k)),tuple(range(k,2*k))[::-1]]+[(a,a+k,(a+1)%k+k,(a+1)%k) for a in range(k)]
            return mesh(name,v,f,mat,'Action',bev)
        # A pear of felt, pointed at the crown, around a moulding.
        felt=[(-6,-58),(-10,-47)]+[(-13.4*sin(t)**.9 if t else 0,-21+21*cos(t)) for t in [pi*.62-k*pi*.62/9 for k in range(9)]]+[(0,0)]+\
             [(13.4*sin(t)**.9,-21+21*cos(t)) for t in [k*pi*.62/9 for k in range(1,10)]]+[(10,-47),(6,-58)]
        core=[(-4.4,-40),(4.4,-40),(5.6,-60),(5.2,-74),(-5.2,-74),(-5.6,-60)]
        under=[(-6.6,-50),(6.6,-50),(5.9,-60),(-5.9,-60)]
        width=11.0-1.9*i/(KEYS-1)
        head=[solid('Felt_%03d'%m,felt,width,'hammer felt',1.5),
              solid('Staple_%03d'%m,under,width-.4,'maple',.4),
              solid('Core_%03d'%m,core,width-1.2,'maple',.8)]
        axle=V((hx,strike-128,top-60*size))
        batches.clear()
        cyl(axle,(hx,strike+3,top-60*size),2.9,'maple','Shank_%03d'%m,14)
        for (g,mat),(vv,ff) in batches.items():
            head.append(mesh('Shank_%03d'%m,vv,ff,mat,'Action',0,True))
        batches.clear()
        parts['hammers'].append((head,axle*.001,hx,strike,size,top,width))
    rail_z=min(p[1].z for p in parts['hammers'])*1000
    ys=[p[1].y*1000 for p in parts['hammers']]
    rail_y=sum(ys)/KEYS-6;wide=2*(KEYBOARD-617.5)
    spots=[p[2] for p in parts['hammers']]
    # The extruded rail with its grooves and screws carries the flanges.
    box('Hammer rail',(0,rail_y,rail_z-16),(1288+wide,18,24),'aluminium',1.2,'Action')
    for z in (-7,-12,-20,-25):box('Rail rib %d'%z,(0,rail_y-9.4,rail_z+z),(1288+wide,2,2.6),'aluminium',.6,'Action')
    batches.clear()
    def screw(x,y,z,dy,dz,r,mat):
        cyl((x,y,z),(x,y+dy,z+dz),r,mat,'Action',16)
    for k in range(17):screw((-616+77*k)*(1+wide/1235),rail_y-8,rail_z-16,-4,0,4,'nickel')
    for x in spots:
        screw(x,rail_y+1,rail_z+4,0,3.2,2.3,'steel')
    # Brass pillars where the levers part.
    ends=[(p+q)/2 for p,q in zip(spots,spots[1:]) if q-p>20]
    for x in ends:
        i=max(k for k,q in enumerate(spots) if q<x)
        l,h=keyspots[i+FIRST],keyspots[i+FIRST+1]
        screw((l+h)/2+(x-(l+h)/2)*.36,324,712,0,44,2.2,'brass')
    # The key stop rail and its nuts.
    for x in (-520,-260,0,260,520):
        screw(x,196,749,0,4,5.5,'nickel')
    for (g,mat),(vv,ff) in batches.items():mesh('Action '+mat,vv,ff,mat,'Action',0,True)
    batches.clear()
    for i,x in enumerate(spots):box('Flange %d'%i,(x,rail_y+3,rail_z+1),(8.6,20,6.5),'maple',.8,'Action')
    box('Key stop rail',(0,196,745),(1262+wide,21,9),'rail wood',2.2,'Action')
    box('Key stop cloth',(0,196,739.6),(1262+wide,23,2.4),'red cloth',.4,'Action')
    # Cast brackets at both ends and at the breaks between the sections.
    breaks=[(p+q)/2 for p,q in zip(spots,spots[1:]) if q-p>20]
    print('Breaks',[round(x) for x in breaks],flush=True)
    top=rail_z-26
    foot=[(400,706),(470,706),(470,712),(452,722),(444,740),(444,top),(rail_y-9,top),(rail_y-9,top-8),(422,752),(418,734),(408,720),(396,712)]
    for k,x in enumerate([-639-wide/2]+breaks+[639+wide/2]):
        n=len(foot);t=5.5 if abs(x)>630+wide/2 else 3.6
        v=[(x+s*t,py,pz) for s in (-1,1) for py,pz in foot]
        f=[tuple(range(n)),tuple(range(n,2*n))[::-1]]+[(q,q+n,(q+1)%n+n,(q+1)%n) for q in range(n)]
        mesh('Bracket %d'%k,v,f,'bracket','Action',1)
    # The key frame below the fronts, with the felt that stops the keys.
    box('Key frame front',(0,28,679),(1240+wide,30,32),'beech',2,'Action')
    box('Key frame felt',(0,42,697),(1238+wide,54,5),'green felt',1.2,'Action')
    for x in (-636-wide/2,636+wide/2):box('Key frame side %d'%x,(x,330,716),(20,300,34),'beech',2,'Action')
    box('Action floor',(0,430,702),(1296+wide,520,8),'shadow',0,'Action')
    box('Back wall',(0,738,752),(1342+wide,8,112),'shadow',0,'Action')
    parts['dampers']=[o for o in S.objects if o.users_collection and o.users_collection[0].name=='Dampers']
    return parts

def action_camera():
    parts=action_scene()
    cam=camera('Exposed action',0,float(os.getenv('ELEV','25')),3.3,(0,.47,.845),1.45*KEYBOARD/617.5)
    pose('front-open')
    for g in ('Lid','Lid trim','Music_desk','Stay'):
        collections[g].hide_render=collections[g].hide_viewport=True
    S.camera=cam
    S.render.resolution_y=round(pixels*395/650)
    softbox('Action light',(0,-.9,1.9),(0,.5,.83),(1.9,.5),14,(1,.95,.87),0)
    return parts,cam

def action_frames():
    global front
    parts,cam=action_camera()
    rest={o:o.matrix_world.copy() for g in parts['keys'] for o in g}
    rest.update({o:o.matrix_world.copy() for h in parts['hammers'] for o in h[0]})
    rest.update({o:o.matrix_world.copy() for o in parts['dampers']})
    def place(t):
        key=around((0,.252,.711),Matrix.Rotation(radians(2.5*t),4,'X'))
        for g in parts['keys']:
            for o in g:o.matrix_world=key@rest[o]
        for objs,axle,_,_,size,_,_ in parts['hammers']:
            turn=around(axle,Matrix.Rotation(-math.asin(46/128)*(1-t),4,'X'))
            for o in objs:o.matrix_world=turn@rest[o]
        for o in parts['dampers']:o.matrix_world=Matrix.Translation((0,0,.011*t))@rest[o]
        bpy.context.view_layer.update()
    # The exact outline of each moving part in every frame, so that a note can
    # show another frame than its neighbours without taking a piece of them along.
    import cv2
    import numpy as np
    size=(S.render.resolution_x,S.render.resolution_y)
    def project(p):
        q=world_to_camera_view(S,S.camera,V(p))
        return (q.x*size[0],(1-q.y)*size[1])
    def filled(objs):
        area=np.zeros((size[1],size[0]),np.uint8)
        for o in objs:
            at=[project(o.matrix_world@v.co) for v in o.data.vertices]
            for f in o.data.polygons:
                cv2.fillPoly(area,[np.round(np.array([at[q] for q in f.vertices])*16).astype(np.int32)],1,cv2.LINE_8,4)
        area=cv2.morphologyEx(area,cv2.MORPH_CLOSE,np.ones((3,3),np.uint8))
        return area
    def outline(area):
        area=cv2.morphologyEx(area,cv2.MORPH_CLOSE,np.ones((3,3),np.uint8))
        found,_=cv2.findContours(area,cv2.RETR_EXTERNAL,cv2.CHAIN_APPROX_NONE)
        c=max(found,key=cv2.contourArea)[:,0]
        # Along the outer edges of the pixels, not through their centres.
        box=[c.min(0)-2,c.max(0)+3]
        big=cv2.resize(area[box[0][1]:box[1][1],box[0][0]:box[1][0]],None,fx=4,fy=4,interpolation=cv2.INTER_NEAREST)
        found,_=cv2.findContours(big,cv2.RETR_EXTERNAL,cv2.CHAIN_APPROX_NONE)
        for loose in (2.6,4,6):
            c=cv2.approxPolyDP(max(found,key=cv2.contourArea),loose,True)[:,0]
            if len(c)<200:break
        assert 3<len(c)<256,len(c)
        return [(float(box[0][0]+(u+.5)/4),float(box[0][1]+(v+.5)/4)) for u,v in c]
    def silhouette(objs):return outline(filled(objs))
    regions=[dict(head=[],shank=[]) for _ in range(KEYS)]
    for k in range(STEPS):
        place(k/(STEPS-1))
        for i,r in enumerate(regions):
            objs=parts['hammers'][i][0]
            r['head'].append(silhouette(objs[:3]))
            r['shank'].append(silhouette(objs[3:]))
    (dest/'action.json').write_text(json.dumps(dict(size=size,notes=regions)))
    place(0)
    front=cam
    if not only or 0 in only:
        os.environ['TAG']='action-'
        try:marks('open')
        except Exception as e:print('marks',repr(e))
    for k in range(STEPS):
        if only and k not in only:continue
        place(k/(STEPS-1))
        # Only the hammers are taken from these.
        at=np.array([p for r in regions for part in r.values() for q in part for p in q])
        (x0,y0),(x1,y1)=at.min(0)-6,at.max(0)+6
        S.render.use_border=True;S.render.use_crop_to_border=False
        S.render.border_min_x=max(x0/size[0],0);S.render.border_max_x=min(x1/size[0],1)
        S.render.border_min_y=1-y1/size[1];S.render.border_max_y=1-y0/size[1]
        still(dest/('action-%d.png'%k))
    if not only or STEPS in only:
        # The same picture without the hammers and dampers.
        S.render.use_border=False
        place(0)
        for o in parts['dampers']+[o for h in parts['hammers'] for o in h[0]]:o.hide_render=True
        still(dest/'action-empty.png')

def keys():
    """Pressed keys, for the application to show one by one.

    In each picture every third key goes down, so that both neighbours of a
    pressed key stay at rest. One more shows all of them down, for the narrow
    space between two pressed keys. The outlines come from a second picture in which
    each key has a number. They hold what a key shows now and what it uncovers.
    """
    import cv2
    import numpy as np
    depth=4;phases=3
    if os.getenv('VIEW')=='action':
        parts,cam=action_camera();S.camera=cam;S.render.resolution_y=round(pixels*395/650)
        view='action'
        own=parts['keys']
        rail=objects['Hammer rail']
    else:
        pose(names[0]);view='front' if names[0].startswith('front') else 'side'
        own=[[objects[q] for q in (['Sharp_%03d'%m] if m%12 in (1,3,6,8,10) else ['Natural_%03d'%m,'Lip_%03d'%m])] for m in range(FIRST,109)]
    w,h=S.render.resolution_x,S.render.resolution_y
    home={o:o.matrix_world.copy() for g in own for o in g}
    def press(t,phase):
        turn=around((0,.252,.711),Matrix.Rotation(radians(2.5*t),4,'X'))
        for i,g in enumerate(own):
            for o in g:o.matrix_world=turn@home[o] if phase==phases or i%phases==phase else home[o]
        bpy.context.view_layer.update()
    def project(p):
        q=world_to_camera_view(S,S.camera,p);return (q.x*w,(1-q.y)*h)
    flip=Matrix.Translation((0,.354,0))@Matrix.Diagonal((1,-1,1,1))
    at=[]
    for t in (0,1):
        press(t,0)
        for g in own:
            for o in g:
                for c in o.bound_box:
                    p=o.matrix_world@V(c);at.append(project(p))
                    if view!='action':at.append(project(flip@p))
    at=np.array(at);x0,y0=np.floor(at.min(0)-5).astype(int);x1,y1=np.ceil(at.max(0)+5).astype(int)
    if view=='action':
        # The rail hides the upper ends of the posts.
        edge=[project(rail.matrix_world@v.co)[1] for v in rail.data.vertices]
        y0=round((min(edge)+max(edge))/2)
    x0,y0,x1,y1=[int(v) for v in (max(x0,0),max(y0,0),min(x1,w),min(y1,h))]
    S.render.use_border=S.render.use_crop_to_border=True
    S.render.border_min_x=(x0+.3)/w;S.render.border_max_x=(x1+.3)/w;S.render.border_min_y=(h-y1+.3)/h;S.render.border_max_y=(h-y0+.3)/h
    pictures=[(0,0)]+[(k,p) for k in range(1,depth+1) for p in range(phases+1)]
    for k,p in pictures:
        if os.getenv('PLAIN'):break
        press(k/depth,p);still(dest/('keys-%s-%d-%d.png'%(view,k,p)))
    plain=bpy.data.materials.new('number');plain.use_nodes=True
    nt=plain.node_tree;nt.nodes.clear()
    info=nt.nodes.new('ShaderNodeObjectInfo');emit=nt.nodes.new('ShaderNodeEmission');out=nt.nodes.new('ShaderNodeOutputMaterial')
    nt.links.new(info.outputs['Object Index'],emit.inputs['Strength']);nt.links.new(emit.outputs[0],out.inputs[0])
    emit.inputs[0].default_value=(1,1,1,1)
    everything=[o for o in S.objects if o.type=='MESH']
    for o in S.objects:
        if o.type=='MESH':
            o.pass_index=0
            for slot in o.material_slots:slot.material=plain
        elif o.type=='LIGHT':o.hide_render=True
    for i,g in enumerate(own):
        for o in g:o.pass_index=(200 if o.name.startswith(('Lever','Post')) else 100)+i
    # A mirrored keyboard takes the place of the reflection in the fallboard.
    mirrored=[]
    if view!='action':
        for g in own:
            for o in g:
                c=o.copy();S.collection.objects.link(c);c.pass_index=o.pass_index+200;mirrored.append((c,o));c.hide_render=True
    in_front=[o for o in everything if not o.hide_render and max((o.matrix_world@V(c)).y for c in o.bound_box)>.165 and o not in home]
    S.world.node_tree.nodes.get('Background').inputs[1].default_value=0
    S.cycles.samples=1;S.cycles.use_adaptive_sampling=False;S.cycles.use_denoising=False;S.cycles.max_bounces=0
    S.cycles.pixel_filter_type='BOX';S.cycles.filter_width=.01
    S.render.image_settings.file_format='OPEN_EXR';S.render.image_settings.color_depth='32'
    def shoot():
        S.render.filepath=str(dest/'numbers.exr');bpy.ops.render.render(write_still=True)
        image=bpy.data.images.load(S.render.filepath,check_existing=False);image.colorspace_settings.name='Non-Color'
        a,b=image.size
        n=np.array(image.pixels[:],np.float32).reshape(b,a,-1)[::-1,:,0].round().astype(int)
        bpy.data.images.remove(image);return n
    def numbers():
        n=shoot()
        if mirrored:
            for c,o in mirrored:c.matrix_world=flip@o.matrix_world;c.hide_render=False
            for o in in_front:o.hide_render=True
            m=shoot()
            for c,o in mirrored:c.hide_render=True
            for o in in_front:o.hide_render=False
            n=np.where((n==0)&(m>=300),m,n)
        return n
    def outlines(area,most=5):
        area=area.astype(np.uint8)
        count,labels,stats,_=cv2.connectedComponentsWithStats(area,connectivity=4)
        out=[]
        for q in sorted(range(1,count),key=lambda q:-stats[q,4])[:most]:
            if stats[q,4]<5:break
            one=cv2.resize((labels==q).astype(np.uint8),None,fx=4,fy=4,interpolation=cv2.INTER_NEAREST)
            found,_=cv2.findContours(one,cv2.RETR_EXTERNAL,cv2.CHAIN_APPROX_NONE)
            for loose in (2.6,4,6,9):
                c=cv2.approxPolyDP(max(found,key=cv2.contourArea),loose,True)[:,0]
                if len(c)<200:break
            if len(c)>2:out.append([[float((u+.5)/4),float((v+.5)/4)] for u,v in c])
        return out
    press(0,0);rest=numbers()
    notes=[[] for _ in own]
    index=lambda n:np.where(n>=100,n%100,-1)
    for k in range(1,depth+1):
        frames=[]
        for p in range(phases):
            press(k/depth,p);now=numbers();frames.append(now)
            for i in range(p,KEYS,phases):
                mine=lambda n,base:n==base+i
                gone=np.zeros(rest.shape,bool);other=np.zeros(rest.shape,bool)
                for base in (100,200,300):
                    gone|=mine(rest,base)&~mine(now,base)
                    if base>100:other|=mine(now,base)
                notes[i].append(dict(key=outlines(mine(now,100)),other=outlines(other),gaps=outlines(cv2.dilate(gone.astype(np.uint8),np.ones((3,3),np.uint8)),6)))
        for i in range(KEYS):
            # Where each of two neighbours would show the other one at rest.
            pairs=[]
            for j in (i+1,i+2):
                if j>=KEYS:pairs.append([]);continue
                a,b=index(frames[i%phases]),index(frames[j%phases])
                free=lambda n,q:(n==q)|(n==-1)
                between=((b==i)&free(a,j))|((a==j)&free(b,i))
                between&=(a!=i)&(b!=j)
                near=cv2.dilate(between.astype(np.uint8),np.ones((3,3),np.uint8))>0
                near&=(free(a,j)|(a==i))&(free(b,i)|(b==j))
                pairs.append(outlines(near) if between.sum()>4 else [])
            notes[i][k-1]['pairs']=pairs
    (dest/('keys-%s.json'%view)).write_text(json.dumps(dict(size=[w,h],band=[x0,y0,x1,y1],depth=depth,phases=phases,notes=notes)))
    print('Keys',view,[x0,y0,x1,y1],flush=True)

def pads():
    """Each damper on its own, for the application to stack.

    The heads overlap in every view. One picture shows the scene without them,
    and the others show every G-th head, so that no head hides another. Light
    and shadows stay those of the complete instrument.
    """
    import cv2
    import numpy as np
    heads=layout['damper_heads']
    strings=('Bass strings','Plain wire','Winding terminations')
    def views():
        if os.getenv('VIEW')=='action':
            if not hasattr(views,'cam'):views.cam=action_camera()[1]
            S.camera=views.cam;S.render.resolution_y=round(pixels*395/650)
            yield 'action',11
            return
        for n in names:
            pose(n)
            yield n,14
    def project(p):
        q=world_to_camera_view(S,S.camera,V(p)*.001)
        return (q.x*S.render.resolution_x,(1-q.y)*S.render.resolution_y)
    def corners(i,lift=0):
        x,y,z,s,w,l=heads[i]
        return [project((x+s*t*l+u,y+t*l,z+v+lift)) for t in (-1,1) for u in (-w,w) for v in (-3.6,28.7)]
    def band(lift):
        w,h=S.render.resolution_x,S.render.resolution_y
        at=np.array([p for i in range(len(heads)) for d in (0,lift) for p in corners(i,d)])
        x0,y0=np.floor(at.min(0)-6).astype(int);x1,y1=np.ceil(at.max(0)+6).astype(int)
        S.render.use_border=S.render.use_crop_to_border=True
        S.render.border_min_x=(x0+.3)/w;S.render.border_max_x=(x1+.3)/w;S.render.border_min_y=(h-y1+.3)/h;S.render.border_max_y=(h-y0+.3)/h
        return [int(v) for v in (x0,y0,x1,y1)]
    parts=[[o for o in S.objects if o.name.startswith('Damper_%03d_'%(i+FIRST))] for i in range(len(heads))]
    everything=[o for o in S.objects if o.type=='MESH']
    own={o for p in parts for o in p}
    seen={o for o in everything if o.visible_camera}-own # not the light cards
    def show(chosen,others):
        """Camera only. Hidden parts still reflect and cast shadows."""
        for o in everything:o.visible_camera=o in seen and others(o)
        for i in chosen:
            for o in parts[i]:o.visible_camera=True
    info={}
    for n,lift in views():
        G=8 if not n.startswith('front') and n!='action' else 3
        info[n]=dict(size=[S.render.resolution_x,S.render.resolution_y],band=band(lift),groups=G,lift=lift,heads=[],shift=[],covers=[])
        for b in range(G+1):
            chosen=[] if b==0 else range(b-1,len(heads),G)
            if b==0:show(chosen,lambda o:True)
            else:show(chosen,lambda o:o.users_collection[0].name in strings or o.name in ('Soundboard',))
            if os.getenv('BARE','') in ('','1' if b==0 else '0'):still(dest/('pads-%s-%d.png'%(n,b)))
    # The same again in plain colours: heads blue, iron red, spruce green.
    for m in list(bpy.data.materials):
        if not m.use_nodes:continue
        nt=m.node_tree;emit=nt.nodes.new('ShaderNodeEmission')
        emit.inputs[0].default_value=(0,0,1,1) if m.name.startswith('damper ') else (1,0,0,1) if m.name in ('plate','gold edge','bronze','cast shade') else (0,1,0,1) if m.name=='spruce' else (0,0,0,1)
        for o in [x for x in nt.nodes if x.type=='OUTPUT_MATERIAL']:nt.links.new(emit.outputs[0],o.inputs[0])
    for o in S.objects:
        if o.type=='LIGHT':o.hide_render=True
    S.view_settings.view_transform='Raw';S.view_settings.look='None';S.view_settings.exposure=0
    S.cycles.samples=6;S.cycles.use_denoising=False;S.cycles.use_adaptive_sampling=False;S.cycles.max_bounces=0
    def blue(path):
        still(path);return cv2.imread(str(path))[...,0]>110
    def outline(area,loose=.7):
        found,_=cv2.findContours(cv2.resize(area,None,fx=4,fy=4,interpolation=cv2.INTER_NEAREST),cv2.RETR_EXTERNAL,cv2.CHAIN_APPROX_NONE)
        c=cv2.approxPolyDP(max(found,key=cv2.contourArea),loose*4,True)[:,0]
        assert 2<len(c)<256
        return [[float((u+.5)/4),float((v+.5)/4)] for u,v in c]
    for n,lift in views():
        r=info[n];x0,y0,x1,y1=band(lift);G=r['groups']
        for b in range(G+1):
            chosen=[] if b==0 else range(b-1,len(heads),G)
            if b==0:show(chosen,lambda o:True)
            else:show(chosen,lambda o:o.users_collection[0].name in strings or o.name in ('Soundboard',))
            area=blue(dest/('pads-%s-%d-plain.png'%(n,b))).astype(np.uint8)
            for i in chosen:
                box=np.zeros_like(area)
                cv2.fillConvexPoly(box,cv2.convexHull(np.round(np.array(corners(i))-(x0,y0)).astype(np.int32)),1)
                one=cv2.morphologyEx(area&cv2.dilate(box,np.ones((5,5),np.uint8)),cv2.MORPH_CLOSE,np.ones((3,3),np.uint8))
                a,c=project(heads[i][:3]),project((*heads[i][:2],heads[i][2]+lift))
                r['heads'].append((i,outline(one)));r['shift'].append((i,[c[0]-a[0],c[1]-a[1]]))
        r['heads']=[p for _,p in sorted(r['heads'])];r['shift']=[p for _,p in sorted(r['shift'])]
        # The iron frame and the lid stand in front of some of the heads.
        free=hit=None
        home={o:o.matrix_world.copy() for o in own}
        for t in (0,.5,1):
            for o in own:o.matrix_world=Matrix.Translation((0,0,.001*lift*t))@home[o]
            bpy.context.view_layer.update()
            show(range(len(heads)),lambda o:False);a=blue(dest/'pads-test.png')
            show(range(len(heads)),lambda o:o.users_collection[0].name not in strings);b=blue(dest/'pads-test.png')
            hit=a if hit is None else hit|a;free=b if free is None else free|b
        for o in own:o.matrix_world=home[o]
        cover=cv2.dilate((hit&~free).astype(np.uint8),np.ones((3,3),np.uint8))&~free.astype(np.uint8)
        # In narrow slices, so that no slice surrounds a visible head.
        for x in range(0,cover.shape[1],24):
            part=np.zeros_like(cover);part[:,x:x+25]=cover[:,x:x+25]
            count,labels,stats,_=cv2.connectedComponentsWithStats(part)
            for q in range(1,count):
                if stats[q,4]>12:r['covers'].append(outline((labels==q).astype(np.uint8),.5))
    for n,r in info.items():
        (dest/('pads-%s.json'%n)).write_text(json.dumps(r));print('Pads',n,len(r['heads']),len(r['covers']),flush=True)

if os.environ['MOTION']=='lid':
    for n in names:lid_frames(n)
elif os.environ['MOTION']=='test':
    import cv2 # needed by the other jobs
    action_camera();still(dest/'test.png')
elif os.environ['MOTION']=='pads':pads()
elif os.environ['MOTION']=='none':pass # for live.py
elif os.environ['MOTION']=='keys':keys()
else:action_frames()
