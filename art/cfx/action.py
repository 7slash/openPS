"""Key front, cheek and music rest in concert grand proportions."""
# Two smaller end blocks let the keys occupy 80.45% of the front.
front=767
pitch=23.75
half=KEYBOARD
key_bed_w=front*2
cmd('parameters.add',name='KeybedThickness',expression='45 mm')
box('Keybed','ink',-front,0,'660 mm-KeybedThickness',key_bed_w,800,'KeybedThickness',2.8)
for side,sg in [('Bass',-1),('Treble',1)]:
    # Cheeks return into the rim behind the keyboard.
    wing=[(767,155)]
    curve(wing,(769,192),(800,182),(800,230),11)
    wing.extend([(800,800),(767,800)])
    slab(side+'_return','ink',[(sg*x,y) for x,y in wing],'660 mm-KeybedThickness','KeybedThickness',2.8)
    wing=[(767,199)]
    curve(wing,(775,210),(800,202),(800,234),10)
    wing.extend([(800,236),(767,236)])
    slab(side+'_wing','ink',[(sg*x,y) for x,y in wing],660,344,2.1)
    cheek=[(0,660),(0,752)]
    curve(cheek,(0,774),(10,775),(50,775),10)
    curve(cheek,(190,775),(245,881),(198,1004),22)
    cheek.extend([(236,1004),(236,660)])
    slab(side+'_scroll','ink',cheek,-767 if sg<0 else 712,55,3.6,'Cabinet','YZ')
    box(side+'_keyblock','ink',-712 if sg<0 else 620,26,660,92,151,94,3.4)
box('Key_front','ink',-712,0,660,1424,25,55,2.8)
box('Key_shadow','shadow',-620,25,660,1240,152,49,1)
box('Fallboard','satin',-711,177,661,1422,30,274,3.6)
box('Fallboard_crown','ink',-711,165,935,1422,47,22,4.1)
box('Action_chest','ink',-711,213,660,1422,23,307,2.9)
box('Fallboard_bead','ink',-709,171.5,921,1418,5.5,7,1.5)
box('Key_slip','ink',-711,4,715,1422,18,4.5,1.4)
box('Key_felt','felt',-619,174,735,1238,2.95,8.8,.45,'Keyboard')
black=lambda m:m%12 in (1,3,6,8,10)
def sharp_x(m,j):
    return -half+j*pitch+{1:-2.45,3:2.45,6:-3.4,8:0,10:3.4}[m%12]
keys=[]
j=0
for m in range(FIRST,109):
    if black(m):
        x=sharp_x(m,j)
        # Raked nose, narrower upper playing surface and a flared foot.
        sections=[];name='Sharp_%03d'%m
        for k,(z,hw,y) in enumerate([(709,5.75,77.1),(738.5,5.61,78.6),(752,4.72,82.5)]):
            pts=[(x-hw,y),(x+hw,y),(x+hw,173),(x-hw,173)]
            sections.append(dict(sketch=profile(name+'_'+str(k),pts,'XY',z)))
        cmd('solid.loft',**add(name,'ebony',.84,'Keyboard'),sections=sections)
    else:
        x=-half+(j+.5)*pitch
        a=x-11.44;b=x+11.44
        left=sharp_x(m-1,j)+6.35 if m>FIRST and black(m-1) else a
        right=sharp_x(m+1,j+1)-6.35 if m<108 and black(m+1) else b
        outline=[(a,27.2),(b,27.2)]
        if b!=right:outline.extend([(b,75.6),(right,75.6)])
        outline.extend([(right,173.6),(left,173.6)])
        if left!=a:outline.extend([(left,75.6),(a,75.6)])
        # The keys below A0 are black, so that a pianist does not lose the way.
        top='ivory' if m>=21 else 'ebony'
        slab('Natural_%03d'%m,top,outline,709,31,.64,'Keyboard')
        box('Lip_%03d'%m,top,a+.03,24.9,737.55,22.82,2.3,2.45,.55,'Keyboard')
        j+=1
    keys.append((m,x))
assert j==52+(5 if MORE else 0)
# The removable shelf, its shallow moulding, a pencil rail and the panel.
box('Desk_shelf','ink',-724,237,965,1448,258,26,3.3,'Music_desk')
box('Desk_ledge','satin',-439,249,991,878,106,14,3.6,'Music_desk')
box('Desk_mat','shadow',-436,252,1005,872,47,2,.7,'Music_desk')
box('Score_lip','ink',-439,241,996,878,8,15,2.8,'Music_desk')
# A shallow crown, narrow waist below rounded shoulders and an eased heel.
desk=[(-379,0),(379,0)]
curve(desk,(394,0),(401,3),(402,18),8)
curve(desk,(405,80),(419,156),(425,208),15)
curve(desk,(428,233),(418,241),(394,243),10)
curve(desk,(270,252),(151,255),(0,255),14)
desk.extend([(-x,z) for x,z in desk[-2:1:-1]])
angle=radians(23)
deskplane=plane([0,327,1005],[1,0,0],[0,sin(angle),cos(angle)])
slab('Solid_music_desk','satin',desk,0,16,3.5,'Music_desk',deskplane)
for i,x in enumerate([-377,-191,0,191,377]):
    rod('Desk_pin_'+str(i),'brass',(x-31,307,1010),(x+31,307,1010),2.75,.3,'Music_desk')
