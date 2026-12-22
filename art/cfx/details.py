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
    rod('Lid_barrel_%02d'%i,'brass',hinge_point(u,512,25.5),hinge_point(u+33.6,512,25.5),3.45,.36,'Lid trim')
for i,x in enumerate([-408,-222,0,222,408]):
    rod('Desk_pin_'+str(i),'brass',(x-34,301,1010.5),(x+34,301,1010.5),2.55,.3,'Music_desk')
# A real row of dampers, aligned with the speaking lengths.
for i,((x,y,z),(u,v,_),voices) in enumerate(runs[:68]):
    dx=(u-x)/(v-y)
    w=5.5 if i<22 else 4.66
    l=min(46-22*i/68, max(7,(v-680)*.14))
    mid=749 if v>815 else v-l-15
    if 22<=i<28:
        mid=675+12*(i-22);l=26+2*(i-22)
    m=x+(mid-y)*dx
    pts=[(m+dx*t+q,mid+t) for q,t in [(-w,-l),(w,-l),(w,l),(-w,l)]]
    slab('Damper_%03d'%(i+21),'ebony',pts,z+4,18,1,'Damper heads')
# Brass screw bosses above the raised ribs of the frame.
for i,(x,y) in enumerate([(-700,538),(-332,541),(152,541),(425,541),(-377,2531),(-589,2480),(-17,1560),(170,1372),(201,1140),(470,954)]):
    rod('Crown_%02d'%i,'brass',(x,y,954),(x,y,961),16,1.2,'Crown fittings',12)
    rod('Bolt_%02d'%i,'nickel',(x,y,961),(x,y,967),7.9,.55,'Crown fittings')
