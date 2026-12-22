"""Internal castings, keys and trim. Executed in the SolidCraft build."""
black=lambda m:m%12 in [1,3,6,8,10]
def sharp_x(m,j):
    return -611+j*23.5+{1:-2.35,3:2.35,6:-3.12,8:0,10:3.12}[m%12]
keys=[];j=0
for m in range(21,109):
    sharp=black(m)
    if sharp:
        x=sharp_x(m,j)
        box('Sharp_%03d'%m,'ebony',x-5.55,87,709,11.1,102.5,44,.8,'Keyboard')
    else:
        x=-611+(j+.5)*23.5
        a=x-11.35;b=x+11.35
        left=sharp_x(m-1,j)+6.05 if m>21 and black(m-1) else a
        right=sharp_x(m+1,j+1)-6.05 if m<108 and black(m+1) else b
        outline=[(a,29.5),(b,29.5)]
        if b!=right: outline.extend([(b,86),(right,86)])
        outline.extend([(right,190),(left,190)])
        if left!=a: outline.extend([(left,86),(a,86)])
        slab('Natural_%03d'%m,'ivory',outline,709,31,.62,'Keyboard')
        j+=1
    keys.append([m,x])
assert j==52 and len(keys)==88
box('Key_felt','felt',-613,190.5,733,1226,3.5,12,.45,'Keyboard')
box('Name_rail','ink',-735,188,913,1470,6,9,1)
box('Key_slip','satin',-737,5,713,1474,21,5,1)
box('Desk_mat','shadow',-471,251,1005,942,51,2,.75,'Music_desk')
box('Score_lip','ink',-474,242,996,948,8,15,2,'Music_desk')
# The swept cast plate, sound ports and pin rail.
apron=[(700,621)]
curve(apron,(413,657),(151,796),(18,1246),15)
curve(apron,(-71,1545),(-50,2064),(-262,2305),16)
curve(apron,(-355,2413),(-472,2455),(-646,2387),10)
plate=inner(82,519)
plate[-1]=(-718,2328)
plate+=apron[::-1]+[(700,519)]
slab('Bell_casting','plate',plate,820,34,5,'Harp')
ports=[(-108,2475,64),(-36,2240,57),(-1,2019,48),(29,1752,46),(59,1520,46),(205,1306,40),(271,1114,38),(372,975,35),(570,839,29)]
for i,(x,y,r) in enumerate(ports):
    cmd('solid.cylinder',name='Port_'+str(i+1),base=[x,y,817],radius=r,height=42,operation='cut',targets=['Bell_casting'])
box('Pin_field','plate',-713,505,812,1412,111,45,4,'Harp')
slab('Back_flange','plate',band(66,80,505),812,69,2,'Harp')
box('Hitch_rail','plate',-711,617,820,779,30,34,4,'Harp')
if stage<4: box('Damper_bank','ebony',-695,671,892,1018,82,10,2,'Harp')
for i,(a,b) in enumerate([((-700,534),(-377,2531)),((-332,548),(-589,2480)),((-331,580),(-17,1560)),((-330,593),(170,1372)),((152,525),(201,1140)),((424,525),(470,954))]):
    x,y=a;u,v=b;d=dist(a,b);dx=11*(v-y)/d;dy=11*(x-u)/d
    pts=[(x-dx,y-dy),(x+dx,y+dy),(u+dx,v+dy),(u-dx,v-dy)]
    slab('Strut_'+str(i),'plate',pts,919,35,4,'Harp')
for i,(x,y) in enumerate([(-700,538),(-332,541),(152,541),(425,541),(-377,2531),(-589,2480),(-17,1560),(170,1372),(201,1140),(470,954)]):
    rod('Strut_seat_'+str(i),'plate',(x,y,858),(x,y,918),19,1.8,'Harp',13)
cmd('solid.combine',name='Cast_trellis',target='Strut_0',tools=['Strut_1','Strut_2','Strut_3'],operation='join')
for i in range(1,4): del parts['Strut_'+str(i)]
# The screw barrels on the straight side.
for i,y in enumerate([641,1488,2285]):
    rod('Hinge_'+str(i),'brass',(-807,y-47,998),(-807,y+47,998),6,1,'Lid_hinges')
if stage>=3:
    exec(Path('art/cfx/finish.py').read_text())
(OUT/'layout.json').write_text(json.dumps(dict(keys=keys,ports=ports,apron=apron,legs=legs)))
