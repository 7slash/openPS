"""Poses and the native player's note and string overlays."""
appviews=('open','half','shut','front-open','front-half','front-shut')
side=camera('Instrument',44,19.8,8.75,*VIEW_SIDE)
front=camera('At the keys',0,36,3.25,*VIEW_FRONT)
# Use additional vertical headroom in tall windows. The host draws the
# instrument behind the top and bottom bars with a fixed horizontal scale.
front.data.sensor_fit='HORIZONTAL'
if any(n in appviews for n in names):
    exec((src/'instrument.py').read_text())
for k in appviews:cams[k]=front if k.startswith('front-') else side
cams.update({
    'foot':camera('Bass foot',-20,42,1.12,(-.365,.415,.906),.514),
    'footplan':camera('Shoe plan',0,85,1.64,(-.368,.383,.907),.565),
    'window':camera('Bass hitch plan',0,89.99,2.43,(-.369,2.396,.89),.995),
    'below':camera('Bearing seat underside',148,-52,1.26,(-.364,.406,.848),.598),
    'bench':camera('Inside the piano',-.3,28,2.25,(-.03,.902,.916),1.87),
    'cheek':camera('Bell returns',42,32,1.88,(.186,1.009,.894),1.12),
    'bell':camera('Crossing to bell',-38,33,2.75,(-.059,1.886,.921),1.59),
    'crest':camera('Rear hollow',23,41,1.71,(-.394,2.277,.908),.996),
    'claw':camera('Looking into the flute',17,27,1.28,(-.375,.411,.914),.642),
    'iron':camera('Plate from the bench',0,25.8,3.9,(-.024,1.21,.886),2.198),
    'ledger':camera('Bearing bar',8,38,2.15,(-.142,.571,.906),1.34),
    'plate':camera('Whole plate',0,89.99,7.45,(0,1.423,.886),2.97),
    'concert':camera('Recital',47,10.5,8.7,(-.132,1.07,.801),3.76),
    'nocturne':camera('Nocturne',61,12.5,9.02,(-.11,1.163,.78),3.78),
    'fall':camera('Keyboard elevation',-9,19,3.1,(-.01,.194,.935),1.99),
    'cap':camera('Ivorite',-43,19,1.17,(.205,.083,.757),.476),
    'rack':camera('Desk front',0,2,3.8,(0,.34,1.129),1.395),
    'keys':camera('Along the keys',-71,12,1.78,(-.04,.116,.79),.89),
    'mechanism':camera('Bass pins',32,36,1.43,(-.46,.649,.913),.87),
    'underframe':camera('Underframe',117,-23,8.4,(-.15,1.24,.77),4.82),
    'catalog':camera('Catalogue',60.3,8.6,10.17,(.5,.7766,.9),4.036),
    'auditorium':camera('Above the bench',-.14,33.2,6.44,(.008,.501,.951),3.41),
    'throat':camera('Cast junction',47,48,2.21,(-.479,1.84,.951),.906),
    'hitch':camera('Pin block',-33,39,1.52,(-.155,.502,.899),1.36),
    'cover':camera('Lid closed',50,23,8.7,(-.08,1.16,.49),3.68),
    'strings':camera('Overstrings',25,58,3.4,(-.12,1.42,.885),1.94),
    'profile':camera('Silhouette',73,10.4,8.95,(-.08,1.24,.841),3.72),
    'touch':camera('Touch',54,25,1.85,(.162,.12,.765),1.14),
    'castor':camera('Swivel',61,16,1.43,(.653,.354,.123),.53),
    'pedals':camera('Pedals',-28,14,1.64,(0,.24,.15),.606),
    'bridge':camera('Bridge',-56,33,1.7,(-.273,1.428,.88),.89),
})
bpy.context.view_layer.update()
collections["Reflection cards"].hide_viewport=True
orig={o:o.matrix_world.copy() for o in S.objects}
desk_parts=[o for o in collections['Music_desk'].objects if o.name!='Desk_shelf' and not o.hide_render]
pivot=V((-.8-WIDER*.001,0,1.006))
STAY=[V((.680+WIDER*.001,.771,.948)),V((.28,.820,1.679))+(lidpt(1272,820,-6)-V((-800+1272*cos(radians(32)),820,1006+1272*sin(radians(32))))-V((6*sin(radians(32)),0,-6*cos(radians(32)))))*.001]
def around(p,m):
    return Matrix.Translation(p)@m@Matrix.Translation(-V(p))
def pose(n):
    lid=n.removeprefix('front-')
    closed=lid in ('shut','cover')
    bare=n in ('window','below','bench','cheek','bell','crest','claw','foot','footplan','iron','ledger','plate','harp','strings','bridge','mechanism','throat','hitch')
    a=0 if closed else 15 if lid=='half' else 32
    hinge=around(pivot,Matrix.Rotation(radians(32-a),4,'Y'))
    fold=around((0,.610,1.0315),Matrix.Rotation(pi,4,'X'))
    hide_desk=not closed and (n=='auditorium' or n in appviews)
    for g in ['Lid','Lid trim','Music_desk','Stay']:
        c=collections[g]
        c.hide_render=bare or (hide_desk and g=='Music_desk') or (closed and g=='Stay')
        c.hide_viewport=c.hide_render
        for o in c.objects:
            o.matrix_world=orig[o]
            if g in ('Lid','Lid trim'):
                o.matrix_world=hinge@orig[o]
                if closed and o.name=='Front_leaf':o.matrix_world=fold@o.matrix_world
            if g=='Stay' and lid=='half' and o.name not in ('Stick_socket','Prop_corbel'):
                bottom=STAY[0];before=STAY[1]-bottom
                after=lidpt(1272,820,-6,15)*.001-bottom
                rot=before.rotation_difference(after).to_matrix().to_4x4()
                o.matrix_world=around(bottom,rot@Matrix.Scale(after.length/before.length,4))@orig[o]
    # The stowed shelf seats behind the action rail. Removing it with the
    # upright desk leaves a sightline to the tuning pins under the shut lid.
    for o in desk_parts:o.hide_viewport=o.hide_render=closed
    if closed:objects['Desk_shelf'].location.z-=.004
    # Cut the direct ceiling glint in plan views. Keep the side strips on
    # the return edge so the gilding reads as metal in the orthographic view.
    objects['Cast highlight'].visible_glossy=not bare
    if 'Horizon sheen' in objects:
        for name in ('Soft end','Mullion'):objects[name].visible_glossy=n!='front-shut'
        for name in ('Spine return','Shoulder return','Horizon sheen'):objects[name].visible_glossy=n=='front-shut'
    S.view_settings.exposure=-.49 if os.getenv('FOUNDRY')=='gold' else -1.03 if os.getenv('FOUNDRY') else -.88 if bare else -.17
    S.camera=cams[n]
    if n=='plate':
        S.camera.data.type='ORTHO';S.camera.data.ortho_scale=2.56
    if n=='harp':
        S.camera.data.type='ORTHO';S.camera.data.ortho_scale=2900*.001
        S.camera.location.y=1.375
    S.render.resolution_x=pixels
    S.render.resolution_y=round(pixels*(1.56 if n=='plate' else 1.68 if n=='harp' else 1.355 if n=='auditorium' else .5725 if n=='catalog' else 1.3 if S.camera==front else 395/650 if n in appviews else .667))
    S.render.film_transparent=n in appviews
    floor.hide_render=bool(os.getenv('FOUNDRY')) or n in appviews or n=='underframe'
    if n in ('underframe','below'):
        if n=='below':objects['Sweep'].hide_render=True
        softbox('Workbench',(1,1,-2),(0,1,.66),(3.3,2),270,(1,.91,.82),0)
    bpy.context.view_layer.update()
def marks(n):
    # Blender's ray_cast uses the view layer; keep hidden proxies out of it too.
    graph=bpy.context.evaluated_depsgraph_get()
    data=bytearray(b'OPS2')
    eye=S.camera.location.copy()
    size=V((S.render.resolution_x,S.render.resolution_y))
    def project(p):
        q=world_to_camera_view(S,S.camera,p)
        return V((q.x,1-q.y))
    def point2(uv):
        assert 0<uv.x<1 and 0<uv.y<1,uv
        data.extend(struct.pack('<HH',round(65535*uv.x),round(65535*uv.y)))

    # Probe along the projected centreline at subpixel intervals. Match the
    # first surface hit to this wire, including its copper windings.
    # The records for a hidden wire are retained with zero runs.
    def spans(name,piece):
        a,b,radius=piece
        delta=b-a
        length=((project(b)-project(a))*size).length
        steps=max(2,math.ceil(3*length))
        def visible(t):
            at=project(a+delta*t)
            if not (0<at.x<1 and 0<at.y<1):return False
            ray=(a+delta*t-eye).normalized()
            hit,_,_,idx,owner,_=S.ray_cast(graph,eye,ray,distance=S.camera.data.clip_end)
            return hit and owner in wire_owner and wire_owner[owner].get(idx)==name
        def boundary(inside,outside):
            # Stop just inside an occlusion. The line should break exactly
            # where a damper, crossing wire or brace covers this string.
            for _ in range(4):
                mid=(inside+outside)*.5
                if visible(mid):inside=mid
                else:outside=mid
            return inside
        first=None
        for j in range(steps+1):
            clear=visible(j/steps)
            if clear and first is None:first=j
            if first is not None and (not clear or j==steps):
                t0=boundary(first/steps,(first-1)/steps) if first else 0.
                t1=1. if clear else boundary((j-1)/steps,j/steps)
                first=None
                p=project(a+delta*t0)
                q=project(a+delta*t1)
                if ((q-p)*size).length<.54:continue
                mid=a+delta*((t0+t1)*.5)
                normal=delta.cross(eye-mid).normalized()*radius
                diameter=((project(mid+normal)-project(mid-normal))*size).length/size.x
                yield p,q,diameter


    fallboard=177;ledge=KEYBOARD+2.5
    def key_surface(i,m,x,reflected=False):
        # Trace the reflection from the virtual eye behind the fallboard.
        camera=S.camera.location*1000
        eye_y=2*fallboard-camera.y if reflected else camera.y
        if m%12 in (1,3,6,8,10):
            w=4.44 if S.camera==front else 4.12
            return [(x+dx,y,752) for dx,y in [(-w,84),(w,84),(w,171.8),(-w,171.8)]]
        # The raised sharps hide more of the naturals in the mirror.
        # Project the nose of a sharp onto the plane of the naturals.
        slope=12/(camera.z-752)
        shoulder=min(75.4,82.5+(82.5-eye_y)*slope-.6)
        w=10.98 if S.camera==front else 10.42
        left,right=x-w,x+w
        if S.camera==front:
            shift=(x-camera.x)*slope
            lo,hi=left,right
            if m>FIRST and m%12 in (2,4,7,9,11):
                lo=layout['keys'][i-1][1]+max(6.6,5.25+shift)
            if m<108 and m%12 in (0,2,5,7,9):
                hi=layout['keys'][i+1][1]-max(6.6,5.25-shift)
            assert left<=lo<hi<=right
            outline=[(left,25.25),(right,25.25),(right,shoulder),(hi,shoulder),
                     (hi,171),(lo,171),(lo,shoulder),(left,shoulder)]
        elif reflected:
            # The treble scroll masks the last few millimetres of the
            # fallboard. Only the inside edge of C8 clears the end block.
            limit=702+WIDER
            tilt=(camera.x-limit)/(fallboard-camera.y)
            nose=max(27,fallboard-(limit-left-1)/tilt)
            if m==108:
                nose,shoulder=76,150
                right=ledge-(camera.x-ledge)*14/(camera.z-754)
            def edge(y):return min(right,limit-(fallboard-y)*tilt)
            assert left<edge(nose) and nose<shoulder
            outline=[(left,nose),(edge(nose),nose),(edge(shoulder),shoulder),(left,shoulder)]
        else:
            # Only the lip is exposed in Side. The end block clips C8.
            def edge(px):return min(74.5,25+(ledge-px)*(25-camera.y)/(camera.x-ledge))
            outline=[(left,26),(right,26),(right,edge(right)),(left,edge(left))]
        return [(px,py,740) for px,py in outline]

    courses=[[] for _ in runs]
    for name,_,_,_,key_index in scale['wires']:
        assert name in wire_paths
        courses[key_index].append(name)
    assert len(wire_paths)==len(scale['wires'])==WIRES
    assert len(layout['keys'])==len(runs)==KEYS
    count=lit=0
    for i,((m,x),(_,_,unisons)) in enumerate(zip(layout['keys'],runs)):
        key=key_surface(i,m,x)
        reflection=key_surface(i,m,x,True)
        assert len(key)==len(reflection)
        data.append(len(key))
        for pt in key:point2(project(V(pt)*.001))
        for px,py,pz in reflection:point2(project(V((px,2*fallboard-py,pz))*.001))
        assert len(courses[i])==unisons
        data.append(unisons)
        for name in courses[i]:
            segments=[] if n.endswith('shut') else [
                s for part in wire_paths[name] for s in spans(name,part)]
            data.extend(struct.pack('<H',len(segments)))
            count+=len(segments)
            lit+=bool(segments)
            for c,d,width in segments:
                point2(c)
                point2(d)
                data.extend(struct.pack('<H',round(65535*width)))
    print('Visible wires',n,lit,'of',WIRES,'in',count,'spans',flush=True)
    assert (count>0)==(not n.endswith('shut'))
    (dest/(os.environ.get('TAG','')+n+'.marks')).write_bytes(data)
