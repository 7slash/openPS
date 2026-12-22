"""Curved console transitions, caster races, brake levers and pedal linkages."""
def rect_loft(name,x,y,sections,mat,g):
    pts=[];f=[];n=24
    for i,(z,w,l,r) in enumerate(sections):
        for j,(sx,sy) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)]):
            for k in range(6):
                t=(j+k/5)*pi/2
                pts.append((x+sx*(w/2-r)+r*cos(t),y+sy*(l/2-r)+r*sin(t),z))
        if i:
            for j in range(n):
                a=n*(i-1)+j;b=n*(i-1)+(j+1)%n
                f.append((a,b,b+n,a+n))
    f.extend([tuple(reversed(range(n))),tuple(range(n*(len(sections)-1),n*len(sections)))])
    mesh(name,pts,f,mat,g)
shader('bronze',(.46,.216,.052),.29,.84,.14)
shader('baize',(.102,.001,.002),.88)
for x,y,nm in layout['legs']:
    top=615 if nm!='Tail' else 633
    for suffix in ['capital','shoulder','heel','shoe']:
        if nm+'_'+suffix in objects:objects[nm+'_'+suffix].hide_render=True
    h=top-514
    rect_loft(nm+' haunch',x,y,[(507,109,109,3),(514,111,112,3)]+
         [(514+(h-16)*sin(a*pi/28),111+104*(1-cos(a*pi/28)),112+135*(1-cos(a*pi/28)),3+4*a/14) for a in range(1,15)],'ink','Leg details')
    box(nm+' flange',(x,y,top-8),(222,256,16),'ink',3,'Leg details')
    box(nm+' band',(x,y,125),(79,79,5),'ink',1.7,'Leg details')
    spin((x,y,92),Z,[(0,32),(2,39),(4,41),(7,42),(7.8,44),(10,44),(11.4,43),(24,43),(25,44),(27,44),(29,42),(31,39)],'brass','Casters',48)
    for z in [103.7,116]:torus((x,y,z),Z,43,.47,'bronze','Casters')
    for side in [-1,1]:
        ax=(side,0,0)
        for rr,dd,wire,mt in [(45,24,1.1,'bronze'),(40,24,.66,'brass'),(34,40,.74,'bronze'),(30,44.7,.85,'brass'),(23,46.5,1.5,'brass'),(16,49,.95,'bronze'),(9,50,.86,'brass')]:
            torus((x+dd*side,y,47),ax,rr,wire,mt,'Casters',48)
        spin((x+50*side,y,47),ax,[(0,8.2),(1.5,8.2),(3.4,6.8),(4,3)],'brass','Casters',32)
        spin((x+9*side,y,86),ax,[(0,10),(5,10),(6,8)],'bronze','Casters',20)
    # Swivel and compact heel brake on the outside of each double wheel.
    beam((x,y-10,97),(x,y-51,68),18,12,'brass','Casters',3)
    cyl((x-15,y-47,70),(x+15,y-47,70),7.5,'bronze','Casters',24,1)
    box('Lock paddle',(x,y-58,78),(51,30,6),'brass',2.4,'Casters',(-.37,0,0))
    for k in range(4):
        cyl((x-21,y-67+5*k,84.9-1.95*k),(x+21,y-67+5*k,84.9-1.95*k),.72,'bronze','Casters',10)

for i,x in enumerate([-69,0,69]):
    objects['Pedal_felt_'+str(i)].hide_render=True
    box('Octagonal mortise',(x,258,78),(37,6,28),'ebony',2.9,'Lyre details')
    box('Pedal liner',(x,253.6,78),(28,3.2,20),'baize',1.4,'Lyre details')
    spin((x,252,78),(0,-1,0),[(0,9.5),(4,9.5),(7,7.3)],'bronze','Lyre details')
    spin((x,302,115),Z,[(0,9.7),(6,9.7),(9,7),(19,6),(21,5),(22,4)],'brass','Lyre details')
    spin((x,302,560),Z,[(0,4),(5,6),(14,6),(17,9),(28,9)],'brass','Lyre details')
    cyl((x,302,127),(x,302,134),5.75,'bronze','Lyre details',6,.45)
for x in [-108,-34,34,108]:
    cyl((x,260,81),(x,258,81),3.5,'brass','Lyre details',24,.6)
    cuboid((x,257.9,81),(5.2,.2,.8),'bronze','Lyre details')
box('Lyre moulding',(0,303,116),(246,90,6),'ink',2,'Lyre details')
for x in [-104,104]:
    for z in [128,578]:box('Post collar',(x,303,z),(37,68,9),'ink',2,'Lyre details')
    spin((x,353,97),(0,370,513),[(0,7),(10,7),(15,5)],'brass','Lyre details')
