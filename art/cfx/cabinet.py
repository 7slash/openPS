"""Continuous lid hinge, brass furniture, music rest and key fronts."""
def lidpt(u,v,h,a=32):
    co=cos(radians(a));si=sin(radians(a))
    return V((-800+u*co-h*si,v,1006+u*si+h*co))
for i in range(47 if stage<4 else 0):
    start=2+34*i
    cyl(lidpt(start,514,25.5),lidpt(start+33.6,514,25.5),3.45,'brass','Lid trim',16,.36)
for i in range(3):
    y=[641,1488,2285][i]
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
for x in [-408,-222,0,222,408]:
    if stage<4:cyl((x-34,301,1010.5),(x+34,301,1010.5),3.45,'brass','Music_desk',20,.45)
    for u in [-9,9]:torus((x+u,301,1010.5),X,2.55,.3,'bronze','Music_desk',12,5)
for x in [-382,382]:
    beam((x,464,996),(x,395,1162),13,10,'ink','Music_desk',2.6)
    cyl((x-11,395,1162),(x+11,395,1162),5.4,'brass','Music_desk',20,.6)
    box('Rest rack',(x,430,994),(23,101,6),'trim',2,'Music_desk')
for x in [-645,-371,-95,181,457,675]:
    cyl((x-51,188,936.5),(x+51,188,936.5),2.8,'brass','Fall trim',20,.34)
box('Fall bead',(0,189,928),(1464,6,6),'ink',2.5,'Fall trim')
for midi,x in layout['keys']:
    if midi%12 not in (1,3,6,8,10):
        box('Overhang %03d'%midi,(x,29.35,738.6),(22.48,3.5,2.65),'ivory',.56,'Key lips')
