"""Poses and the native player's note and string overlays."""
appviews=('open','half','shut')
apps=camera('Instrument',56,13.2,9.2,(-.112,1.12,.727),3.88)
for k in appviews:cams[k]=apps
cams.update({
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
    closed=n in ('shut','cover')
    bare=n in ('harp','strings','bridge','mechanism','throat','hitch')
    a=0 if closed else 15 if n=='half' else 32
    hinge=around(pivot,Matrix.Rotation(radians(32-a),4,'Y'))
    fold=around((0,.610,1.0315),Matrix.Rotation(pi,4,'X'))
    for g in ['Lid','Lid trim','Music_desk','Stay']:
        c=collections[g]
        c.hide_render=bare or (n=='auditorium' and g=='Music_desk') or (closed and g in ('Music_desk','Stay'))
        c.hide_viewport=c.hide_render
        for o in c.objects:
            o.matrix_world=orig[o]
            if g in ('Lid','Lid trim'):
                o.matrix_world=hinge@orig[o]
                if closed and o.name=='Front_leaf':o.matrix_world=fold@o.matrix_world
            if g=='Stay' and n=='half' and o.name not in ('Stick_socket','Prop_corbel'):
                bottom=V((.680,.771,.948));before=V((.28,.820,1.679))-bottom
                after=lidpt(1272,820,-6,15)*.001-bottom
                rot=before.rotation_difference(after).to_matrix().to_4x4()
                o.matrix_world=around(bottom,rot@Matrix.Scale(after.length/before.length,4))@orig[o]
    # Cut the direct ceiling glint in plan views. Keep the side strips on
    # the return edge so the gilding reads as metal in the orthographic view.
    objects['Cast highlight'].visible_glossy=n not in ('harp','throat','strings','hitch','mechanism')
    S.view_settings.exposure=-.88 if n in ('harp','hitch','throat','strings','mechanism') else -.17
    S.camera=cams[n]
    if n=='harp':
        S.camera.data.type='ORTHO';S.camera.data.ortho_scale=2900*.001
        S.camera.location.y=1.375
    S.render.resolution_x=pixels
    S.render.resolution_y=round(pixels*(1.68 if n=='harp' else 1.355 if n=='auditorium' else .5725 if n=='catalog' else 395/650 if n in appviews else .667))
    S.render.film_transparent=n in appviews
    floor.hide_render=n in appviews or n=='underframe'
    if n=='underframe':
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
    count=0
    for (m,x),(start,end,voices) in zip(layout['keys'],runs):
        sharp=m%12 in (1,3,6,8,10)
        w,y,b,z=(4.44,83,172,752.25) if sharp else (10.98,25.25,75.6,740.3)
        for pt in [(x-w,y,z),(x+w,y,z),(x+w,b,z),(x-w,b,z)]:point2(pt)
        segments=[]
        if n!='shut':
            a=V(start)+V((0,0,2.5));b=V(end)+V((0,0,2.5))
            steps=max(48,round((b-a).length/4))
            first=None
            for j in range(steps+1):
                p=a.lerp(b,j/steps)
                if visible(p):
                    if first is None:first=p
                    last=p
                if first is not None and (p!=last or j==steps):
                    if (last-first).length>5:segments.append((first,last))
                    first=None
        count+=len(segments)
        data.append(len(segments))
        for c,d in segments:point2(c);point2(d)
    print('Wire spans',n,count,flush=True)
    assert (count>0)==(n!='shut')
    (dest/(os.environ.get('TAG','')+n+'.marks')).write_bytes(data)
