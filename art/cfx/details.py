"""Small-scale construction features that remain visible in the native file."""
# Sectioned transition from tapered legs to the wider keybed feet.
def capital(n,x,y,top):
    sec=[]
    for i in range(6):
        t=i/5
        z=514+t*(top-22-514)
        d=1-sqrt(1-t*t)
        u=54.5+50*d;v=54.5+64*d
        pts=[(x-u,y-v),(x+u,y-v),(x+u,y+v),(x-u,y+v)]
        sec.append(dict(sketch=profile(n+'_s'+str(i),pts,'XY',z)))
    cmd('solid.loft',**add(n,'ink',3,'Supports'),sections=sec)
# A piano hinge runs from the straight side to the treble corner.
def hinge_point(u,y,h):
    return (-800+u*cos(theta)-h*sin(theta),y,1006+u*sin(theta)+h*cos(theta))
for i in range(47):
    u=2+i*34
    rod('Lid_barrel_%02d'%i,'brass',hinge_point(u,606,25.5),hinge_point(u+33.6,606,25.5),3.45,.36,'Lid trim')
for x,y,n in legs:
    capital(n+'_capital',x,y,615 if n!='Tail' else 633)
for x,y,n in legs:
    for sign in [-1,1]:
        for suffix,d1,d2,r,mat in [('boss',41,45,34,'brass'),('race',45,46.5,26,'nickel'),('cap',46.5,49,18,'brass'),('stud',49,51,8,'brass')]:
            rod(n+'_'+suffix+str(sign),mat,(x+d1*sign,y,47),(x+d2*sign,y,47),r,1,'Supports')
    box(n+'_heel','ink',x-43,y-43,122,86,86,5,1,'Supports')
for i,y in enumerate([688,1423,2385]):
    rod('Hinge_'+str(i),'brass',(-807,y-47,998),(-807,y+47,998),6,1,'Lid_hinges')
    box('Hinge_tab_'+str(i),'brass',-804,y-46,960,4,92,32,1,'Lid_hinges')
