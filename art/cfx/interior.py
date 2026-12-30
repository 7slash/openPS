"""Native plate, pinblock and soundboard openings on the measured plan."""
web,heels=stations(skeleton())
include('finish')
seats=[(54.4,894),(151,894),(180,894),(347.7,894),(441.1,894),(530,894)]
studs=[(256,436),(345,613),(434,683),(524,715),(494,667),(451,635),
       (401,581),(370,525),(352,468),(341,395),(323,244),(311,176),
       (297,116),(275,80),(229,56),(188,50)]
apron=soundboard_lip()
# Widen the landing where the first three treble groups meet the shelf.
for i in range(17,27):
    x,y=apron[i]
    apron[i]=(x-22*ease((i-16)/5)*ease((27-i)/4),y)
bell=inner(86,xy(0,769)[1])
# End the outside wall at the upper bass shoulder rather than closing the
# cavity there. The curved inner boundary leaves the spruce field exposed.
bend=next(i for i,p in enumerate(bell) if p[0]<-665 and p[1]>2490)
bell=bell[:bend+1]+apron[::-1]
# A tongue of the lower plate carries the first bank of plain wires.
# It follows the hitch row into the underside of the bass crossing.
def hitch_bank():
    left=[]
    right=[]
    for k in range(WOUND,WOUND+23):
        a,b,_=runs[k]
        d=[(j-i)/dist(a,b) for i,j in zip(a,b)]
        p=[b[j]+d[j]*45 for j in (0,1)]
        left.append((p[0]-34,p[1]-12))
        right.append((p[0]+36,p[1]+47))
    return left,right
left,right=hitch_bank()
# Keep the entire shelf inside the plan of the two crossing bridges.
shelf=[apron[66]]+left+apron[24:30]+right[-3::-1]+[apron[65]]
def hitches(k):
    a,b,num=runs[k]
    dx,dy,_=[(j-i)/dist(a,b) for i,j in zip(a,b)]
    for j in range(num):
        along=(45 if k<46+MORE else 39)+9.1*j
        across=(j-1)*3.5
        yield (b[0]+along*dx+across*dy,b[1]+along*dy-across*dx,2.15)
table_drills=[pin for k in range(WOUND,WOUND+23) for pin in hitches(k)]
table_plan=profile('Hitch_table',shelf,'XY',812,bores=table_drills)
cmd('solid.extrude',**add('Hitch_table','plate',.65,'Harp'),sketch=table_plan,distance=36)
bell_drills=[pin for k in range(WOUND+23,KEYS) for pin in hitches(k)]
# An inset ledge across the upper eye anchors the eight long singles.
# The remaining copper wound strings fan out to a single curved hitch bank.
ledge=path((91,111),(90,108,92,107,96,107,6),(143,102),
           (147,102,146,106,145,112,5),(140,140),
           (139,147,137,149,129,149,6),(108,149),(100,149,99,146,97,139,6))
bank=[(0,166,89),(5,187,101),(10,207,119),(16,228,153),
      (21,241,189),(26,253,233),(31,262,278),(36,270,326)]
bass_drills=[xy3(102+3.65*i,98-.47*i,2.55) for i in range(8)] if SINGLES==8 else \
    [xy3(101+27.5*i/(SINGLES-1),99.5-3.6*i/(SINGLES-1)-4.4*(i%2),2.2) for i in range(SINGLES)]
others=WIRES-SINGLES-3*(KEYS-WOUND)
bass_drills.extend(xy3(*sample(bank,36*i/(others-1)),2.55) for i in range(others))
bell_plan=profile('Bell_casting',bell,'XY',812,holes=[ledge],
                  bores=[xy3(u,v,4.65) for u,v in studs]+bell_drills+bass_drills)
cmd('solid.extrude',**add('Bell_casting','plate',1.4,'Harp'),sketch=bell_plan,distance=42)
# Recess the eight singles below the curved brow. The cutter overlaps
# the open part of the window so there is no separate lip along its front.
pocket=path((87,94),(81,77,95,74,114,74,14),(137,74),
            (148,74,150,80,148,90,9),(144,115),(94,119))
recess=profile('Bass_ledge',pocket,'XY',843)
cmd('solid.extrude',name='Bass_shelf_cut',sketch=recess,distance=18,
    operation='cut',targets=['Bell_casting'])
ports=port_layout()
for i,(x,y,r) in enumerate(ports):
    cmd('solid.cylinder',name='Port_'+str(i+1),base=[x,y,810],radius=r,height=48,
        operation='cut',targets=['Bell_casting'])
cup=xy3(487,690,10.8*SX)
cmd('solid.cylinder',name='Cup_recess',base=[*cup[:2],836],radius=cup[2],height=22,
    operation='cut',targets=['Bell_casting'])
rod('Recess_floor','ebony',(*cup[:2],836),(*cup[:2],838),cup[2]-1,1,'Harp')
field=[xy(49,903),xy(537,903)]
field+=[xy(u,front_curve(u)-3.8) for u in range(537,48,-4)]
drill=profile('Pin_field',field,'XY',812,bores=[(x,y,4.05) for x,y,z in pins]+[xy3(u,v,5.2) for u,v in seats])
cmd('solid.extrude',**add('Pin_field','plate',.55,'Harp'),sketch=drill,distance=42)
# A short fifth web below the bearing bar, just ahead of the damper bank.
spur=path((255.6,806),(258.1,806),(260.1,843),(256.5,843))
slab('Short_stay','plate',spur,854,62,1.7,'Harp')
# The long straight bass liner belongs to the case. The casting returns
# only around the curved back of the bell, leaving the bass triangle open.
flange=inner(63,239)[:bend+1]+inner(86,239)[:bend+1][::-1]
slab('Back_flange','plate',flange,812,67,2.5,'Harp')
slab('Cast_frame','plate',web[0],916,37,5.8,'Harp',holes=web[1:])
# Shaped feet replace the cylindrical columns on the keyboard side. Sample
# the same transverse sections as the finished surface, using fewer stations.
for stem in heels:
    name=stem['name']+'_foot'
    sections=[]
    for index,t in enumerate([0,.09,.19,.30,.42,.54,.65,.76,.86,.94,1.]):
        x,y,r,base,z=flared_section(stem,t)
        shape=[(x-r,base),(x+r,base),(x+r,z)]
        if stem['name']=='Bass':
            shape.extend((x+s*(r-6.7),z-max(.012,flute(stem,t,s))) for s in (.87,.69,.48,.23,0,-.23,-.48,-.69,-.87))
        shape.append((x-r,z))
        section=profile(name+str(index),shape,plane([0,round(y,4),0],[1,0,0],[0,0,1]),0)
        sections.append(dict(sketch=section))
    cmd('solid.loft',**add(name,'plate',1.8,'Harp'),sections=sections)
# Open the same fixing holes through the sculpted heels as the lower field.
for name,holes in [('Return',seats[:1]),('Bass',seats[1:3]),
                   ('Tenor',seats[3:4]),('Treble',seats[4:5])]:
    cutter=profile(name+'_seat',[], 'XY',850,bores=[xy3(u,v,5.2) for u,v in holes])
    cmd('solid.extrude',name=name+'_bolt_clearance',sketch=cutter,distance=55,
        operation='cut',targets=[name+'_foot'])
# The native frame uses short, deep webs below the curved upper ends.
buttresses=[
    [(531.5,779),(536,779),(536,882),(531.5,882)],
    [(330,286),(334,290),(313,312),(282,351),(277,348),(306,311)],
    [(155,51),(164,51),(160,80),(152,80)],
    [(56,76),(62,71),(73,85),(65,89)],
    [(354.2,616),(358.5,616),(358.1,625),(354,625)],
    [(447.4,690),(451.4,690),(451.1,699),(447,699)]]
for i,pts in enumerate(buttresses):
    slab('Abutment_%02d'%i,'plate',path(*pts),854,62,1.6,'Harp')
include('pinblock')
lay=dict(pocket=pocket,bass_drills=bass_drills,seats=seats,studs=studs,shelf=shelf,table_drills=table_drills,bell_drills=bell_drills,keys=keys,ports=ports,apron=apron,legs=legs,web=web,heels=heels,bell=bell,field=field,buttresses=buttresses,
         desk=desk,stops=pedal_stations,damper_heads=damper_heads,cup=cup)
(OUT/'layout.json').write_text(json.dumps(lay))
