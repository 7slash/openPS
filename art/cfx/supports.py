"""Lid prop seat, underframe and pedal stay anchors."""
# The prop foot is carried by the inner wall, clear of the plate and upper treble.
seat=[(644,929),(655,919),(705,903),(727,884),(734,884),(734,936),(644,936)]
# Extrude toward the player. The liner starts at x=735.
slab('Prop_corbel','ink',seat,0,80,2.4,'Cabinet',plane([0,810,0],[1,0,0],[0,0,1]))
box('Stick_socket','brass',654,737,936,52,68,4,1,'Cabinet')
for k in (-1,1):
    x=k*130
    box('Brace_mount_'+str(k),'ink',x-20,671,575,40,19,40,3,'Underframe')
    rod('Brace_screw_'+str(k),'brass',(x,671,597),(x,667,597),5.3,.5,'Underframe')
# Three stays under the belly. Chord ends stop short of the tail leg plate.
for i,(a,b) in enumerate([((-624,806),(-579,2490)),((-230,806),(-326,2328)),((276,806),(-49,2480))]):
    x,y=a;u,v=b
    d=dist(a,b);nx=33*(v-y)/d;ny=33*(x-u)/d
    pts=[(x-nx,y-ny),(x+nx,y+ny),(u+nx,v+ny),(u-nx,v-ny)]
    slab('Underbrace_'+str(i),'ink',pts,602,31,4.5,'Underframe')
    for j,t in enumerate([.05,.34,.66,.95]):
        dx=x+(u-x)*t;dy=y+(v-y)*t
        rod('Rib_screw_%d_%d'%(i,j),'nickel',(dx,dy,600),(dx,dy,602),6,.55,'Underframe')
# Inset leg-fixing washers visible from below the rim.
for x,y,n in legs:
    z=593 if n!='Tail' else 611
    for i,sign in enumerate([-1,1]):
        for j,side in enumerate([-1,1]):
            dx=x+109*sign;dy=y+105*side
            rod(n+'_fastener_%d_%d'%(i,j),'nickel',(dx,dy,z-4),(dx,dy,z),3.4,.5,'Underframe')
