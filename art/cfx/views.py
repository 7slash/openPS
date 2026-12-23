"""Poses and the native player's note and string overlays."""
appviews=('open','half','shut','front-open','front-half','front-shut')
side=camera('Instrument',44,19.8,8.75,(-.116,1.085,.66),4.14)
front=camera('At the keys',0,36,3.25,(0,.472,.842),2.075)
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
pivot=V((-.8,0,1.006))
def around(p,m):
    return Matrix.Translation(p)@m@Matrix.Translation(-V(p))
def pose(n):
    lid=n.removeprefix('front-')
    closed=lid in ('shut','cover')
    bare=n in ('window','below','bench','cheek','bell','crest','claw','foot','footplan','iron','ledger','plate','harp','strings','bridge','mechanism','throat','hitch')
    a=0 if closed else 15 if lid=='half' else 32
    hinge=around(pivot,Matrix.Rotation(radians(32-a),4,'Y'))
    fold=around((0,.610,1.0315),Matrix.Rotation(pi,4,'X'))
    for g in ['Lid','Lid trim','Music_desk','Stay']:
        c=collections[g]
        c.hide_render=bare or ((n=='auditorium' or n in appviews) and g=='Music_desk') or (closed and g in ('Music_desk','Stay'))
        c.hide_viewport=c.hide_render
        for o in c.objects:
            o.matrix_world=orig[o]
            if g in ('Lid','Lid trim'):
                o.matrix_world=hinge@orig[o]
                if closed and o.name=='Front_leaf':o.matrix_world=fold@o.matrix_world
            if g=='Stay' and lid=='half' and o.name not in ('Stick_socket','Prop_corbel'):
                bottom=V((.680,.771,.948));before=V((.28,.820,1.679))-bottom
                after=lidpt(1272,820,-6,15)*.001-bottom
                rot=before.rotation_difference(after).to_matrix().to_4x4()
                o.matrix_world=around(bottom,rot@Matrix.Scale(after.length/before.length,4))@orig[o]
    # Cut the direct ceiling glint in plan views. Keep the side strips on
    # the return edge so the gilding reads as metal in the orthographic view.
    objects['Cast highlight'].visible_glossy=not bare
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
    data=bytearray()
    def point2(p):
        u,v,_=world_to_camera_view(S,S.camera,V(p)*.001)
        assert 0<u<1 and 0<v<1,(p,u,v)
        data.extend(struct.pack('<HH',round(65535*u),round(65535*(1-v))))
    def visible(p):
        origin=p*.001
        delta=S.camera.location-origin
        return not S.ray_cast(graph,origin,delta.normalized(),distance=delta.length)[0]
    # Keep a highlight on the part of the string that is actually visible.
    # If the middle of a unison is hidden, try its outside wires, then the
    # short run over the tuning pins. No light should pass through a brace.
    def spans(start,end):
        a,b=V(start),V(end)
        steps=max(32,round((b-a).length/3))
        first=None
        for j in range(steps+1):
            p=a.lerp(b,j/steps)
            if visible(p):
                if first is None:first=p
                last=p
            if first is not None and (p!=last or j==steps):
                if (last-first).length>5:yield first,last
                first=None
    def course(i,start,end):
        lift=V((0,0,2.0))
        segments=list(spans(V(start)+lift,V(end)+lift))
        if not segments:
            for (_,a,b,_,k),pin in zip(scale['wires'],scale['pins']):
                if k!=i:continue
                segments=list(spans(V(a)+lift,V(b)+lift))
                if not segments:
                    segments=list(spans(V((*pin[:2],868)),V(a)+lift))
                if segments:break
        return segments

    def key_surface(i,m,x):
        # A raised sharp occludes a little of the white key on its far side.
        # Project its upper edge onto the plane of the naturals. For the
        # shallower side camera only the exposed front lip is clear.
        if m%12 in (1,3,6,8,10):
            return [(x+dx,y,752.25) for dx,y in [(-4.44,83),(4.44,83),(4.44,172),(-4.44,172)]]
        left,right=x-10.98,x+10.98
        outline=[(left,25.25),(right,25.25)]
        if S.camera==front:
            eye=front.location*1000
            slope=12/(eye.z-752)
            shoulder=min(75.6,82.5+(82.5-eye.y)*slope)
            shift=(x-eye.x)*slope
            lo,hi=left,right
            if m>21 and m%12 in (2,4,7,9,11):
                lo=layout['keys'][i-1][1]+max(6.6,5.25+shift)
            if m<108 and m%12 in (0,2,5,7,9):
                hi=layout['keys'][i+1][1]-max(6.6,5.25-shift)
            assert left<=lo<hi<=right
            outline.extend([(right,shoulder),(hi,shoulder),(hi,171),(lo,171),
                            (lo,shoulder),(left,shoulder)])
        else:
            outline.extend([(right,75.6),(left,75.6)])
        return [(px,py,740.3) for px,py in outline]

    count=0
    assert len(layout['keys'])==len(runs)==88
    for i,((m,x),(start,end,_)) in enumerate(zip(layout['keys'],runs)):
        # Each record stores a key outline and its darker reflection in the
        # polished face at y=177, followed by visible string endpoints.
        key=key_surface(i,m,x)
        data.append(len(key))
        for pt in key:point2(pt)
        for px,py,pz in key:point2((px,354-py,pz))
        segments=[] if n.endswith('shut') else course(i,start,end)
        count+=len(segments)
        data.append(len(segments))
        for c,d in segments:point2(c);point2(d)
    print('Wire spans',n,count,flush=True)
    assert (count>0)==(not n.endswith('shut'))
    (dest/(os.environ.get('TAG','')+n+'.marks')).write_bytes(data)
