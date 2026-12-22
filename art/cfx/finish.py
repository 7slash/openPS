"""The string scale and small mechanical parts of the full SolidCraft assembly."""
def sample(points,u):
    for a,b in zip(points,points[1:]):
        if u<=b[0]:
            t=(u-a[0])/(b[0]-a[0])
            return tuple(p+t*(q-p) for p,q in zip(a[1:],b[1:]))
    return points[-1][1:]
bass=[(0,-502,2290),(4,-456,2080),(10,-343,1711),(16,-209,1410),(21,-113,1194)]
discant=[(22,-383,2308),(26,-262,2128),(32,-180,1816),(38,-109,1510),(43,-43,1316),(50,75,1095),(56,178,961),(62,302,845),(70,444,755),(78,561,707),(87,684,672)]
start=[(0,-679),(21,-365),(22,-289),(49,117),(50,189),(66,389),(67,458),(87,690)]
wires=[];runs=[]
for k in range(88):
    num=1 if k<8 else 2 if k<13 else 3
    wound=k<=21
    x,=sample(start,k);u,v=sample(bass if wound else discant,k)
    z=885 if wound else 869
    y=565
    r=1.76-.052*k if wound else .53-.0018*(k-22)
    inc=7 if num==2 else 3.9
    for i in range(num):
        gap=(i-(num-1)/2)*inc
        a=(x+gap,y,z);b=(u+gap,v,z)
        n='Wire_%03d_%d'%(k+21,i+1)
        rod(n,'copper' if wound else 'steel',a,b,r,0,'Strings')
        wires.append([n,a,b,r,k])
    runs.append([[x,y,z],[u,v,z],num])
assert len(wires)==243
(OUT/'strings.json').write_text(json.dumps(dict(wires=wires,runs=runs)))
# Each swivel fork carries two wheel cheeks and a pair of turned hub caps.
for x,y,n in legs:
    for sign in [-1,1]:
        for suffix,d1,d2,r,mat in [('boss',41,45,34,'brass'),('race',45,46.5,26,'nickel'),('cap',46.5,49,18,'brass'),('stud',49,51,8,'brass')]:
            rod(n+'_'+suffix+str(sign),mat,(x+d1*sign,y,47),(x+d2*sign,y,47),r,1,'Supports')
    box(n+'_heel','ink',x-43,y-43,122,86,86,5,1,'Supports')
    if stage<4: box(n+'_shoulder','ink',x-60,y-62,514,120,124,12,2,'Supports')
for i,x in enumerate([-91,0,91]):
    # Broad toe curves, rolled underneath at the leading edge.
    outline=[(x-10,151),(x-16,113)]
    curve(outline,(x-26,64),(x-28,43),(x,41),10)
    curve(outline,(x+28,43),(x+26,64),(x+16,113),10)
    outline+=[(x+10,151)]
    slab('Pedal_spoon_'+str(i),'brass',outline,65,16,5,'Lyre')
    box('Pedal_felt_'+str(i),'felt',x-19,238,63,38,7,36,2,'Lyre')
# Large twin brass leaves on the straight side and small trim under the fall.
for i,y in enumerate([641,1488,2285]):
    box('Hinge_tab_'+str(i),'brass',-804,y-46,960,4,92,32,1,'Lid_hinges')
for i in range(3):
    cmd('solid.combine',target='Pedal_'+str(i),tools=['Pedal_spoon_'+str(i)],name='Spoon_union_'+str(i),operation='join')
    del parts['Pedal_spoon_'+str(i)]
    cmd('solid.cylinder',operation='cut',name='Pedal_slot_'+str(i),targets=['Pedal_felt_'+str(i)],base=[(i-1)*91,237,81],axis=[0,1,0],height=9,radius=12)
