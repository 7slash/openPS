"""Scaled pedal lyre and tapered, spoon-ended pedals."""
box('Lyre_head','ink',-140,259,587,280,104,28,3.2,'Lyre')
box('Lyre_foot','ink',-121,260,52,242,87,65,5.8,'Lyre')
for side,x in enumerate([-104,104]):
    box('Lyre_post_'+str(side),'ink',x-16,271,117,32,64,470,3.3,'Lyre')
    rod('Lyre_brace_'+str(side),'ink',(x,352,95),(x,722,608),4.7,.55,'Lyre')
pedal_stations=[(259,0,78,7.5,6.3),(232,0,75,6.5,5),(211,.3,72,6.7,4.9),
                (194,1,70,8,4.8),(173,2,69.5,13,5.1),(153,3,70,15.7,5.3),
                (142,3,71.3,15.2,5.1),(136,3,72.8,12,4.5),(133,3,73.6,7,3.6),
                (132,3,74,2,2)]
for i,x in enumerate([-69,0,69]):
    rod('Pedal_rod_'+str(i),'brass',(x,302,117),(x,302,587),3.8,.45,'Lyre')
    sections=[]
    n='Pedal_'+str(i)
    for k,(y,dx,z,w,r) in enumerate(pedal_stations):
        fp=plane([x+(i-1)*dx,y,z],[1,0,0],[0,0,1])
        oval=[(w*cos(j*math.pi/6),r*sin(j*math.pi/6)) for j in range(12)]
        sections.append(dict(sketch=profile(n+'s'+str(k),oval,fp,0)))
    cmd('solid.loft',**add(n,'brass',.28,'Lyre'),sections=sections)
    box('Pedal_felt_'+str(i),'felt',x-14,255,65,28,5,26,1.8,'Lyre')
    cmd('solid.cylinder',operation='cut',name='Pedal_slot_'+str(i),targets=['Pedal_felt_'+str(i)],base=[x,254,78],axis=[0,1,0],height=7,radius=9)
