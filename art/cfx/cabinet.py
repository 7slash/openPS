"""Continuous lid hinge, brass furniture, music rest and key fronts."""
def lidpt(u,v,h,a=32):
    co=cos(radians(a));si=sin(radians(a))
    return V((-800+u*co-h*si,v,1006+u*si+h*co))
for i in range(3):
    y=[688,1423,2385][i]
    for off in [-32,0,32]:
        cyl((-804,y+off,977),(-806,y+off,977),4,'brass','Hinges',18,.8)
        cuboid((-806.2,y+off,977),(.6,1.1,5.9),'bronze','Hinges')
        torus((-807,y+off/1.45,998),Y,6,.35,'bronze','Hinges')
    box('Upper hinge',lidpt(15,y,-1),(32,91,3),'brass',1,'Lid trim',(0,-radians(32),0))
    for off in [-32,0,32]:
        cyl(lidpt(21,y+off,-2),lidpt(21,y+off,-4),3,'bronze','Lid trim',16,.5)
for u in [1230,1272,1306]:
    spin(lidpt(u,820,0),(-sin(radians(32)),0,cos(radians(32))),[(-9,9),(-9,15),(-6,17),(-1,21),(0,21),(0,10)],'brass','Lid trim',32,True)
box('Stick hinge',(680,768,943),(51,69,14),'brass',3,'Stay')
cyl((680,737,952),(680,803,952),14,'brass','Stay',32,1)
cyl((680,733,952),(680,805,952),7,'bronze','Stay',20,1)
for dx in [20,35]:
    beam((680+dx,776,950),(534+dx,793,1224),17,14,'ink','Stay',3.4)

for x in [-377,-191,0,191,377]:
    for u in [-9,9]:torus((x+u,307,1010),X,2.74,.29,'bronze','Music_desk',18,7)
    box('Hinge strap',(x,310,1007),(56,10,2),'bronze',.75,'Music_desk')
for x in [-361,361]:
    beam((x,469,996),(x,393,1158),12,8,'ink','Music_desk',2.6)
    cyl((x-11,393,1158),(x+11,393,1158),4.6,'brass','Music_desk',20,.6)
    box('Rest rack',(x,426,994),(22,107,6),'trim',2,'Music_desk')
for i in range(37):
    x=-702+i*38
    cyl((x,174,933),(x+37.5,174,933),2.08,'brass','Fall trim',18,.35)
box('Fall moulding',(0,173,927),(1415,6,5.3),'ink',2.5,'Fall trim')
box('Felt return',(0,174.7,740.7),(1238,2,5),'felt',.7,'Fall trim')
# Key fronts have a distinct thin cover. Endblocks step away from the slip.
for x in [-665.8,665.8]:
    box('Endblock reveal',(x,27.2,749.8),(90.5,4,3.6),'trim',1,'Fall trim')
    box('Endblock step',(x,26,716),(91,6.4,4),'ink',1.6,'Fall trim')
box('Ledge bead',(0,241,1008),(871,4,5),'ink',1.7,'Music_desk')
