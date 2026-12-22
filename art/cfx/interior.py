"""Native plate, pinblock and soundboard openings on the measured plan."""
web=skeleton()
apron=soundboard_lip()
bell=inner(86,xy(0,769)[1])
# End the outside wall at the upper bass shoulder rather than closing the
# cavity there. The curved inner boundary leaves the spruce field exposed.
bend=next(i for i,p in enumerate(bell) if p[0]<-665 and p[1]>2490)
bell=bell[:bend+1]+apron[::-1]
slab('Bell_casting','plate',bell,812,42,5,'Harp',holes=[web[1]])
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
slab('Pin_field','plate',field,812,42,4,'Harp')
slab('Back_flange','plate',band(63,84,239),812,67,2.5,'Harp')
slab('Cast_frame','plate',web[0],916,37,5.8,'Harp',holes=web[1:])
# Flared lands carry the elevated casting onto the lower plate.
lands=[(53,893,4.15),(165,889,15),(347,894,5.5),(441,894,5.5),
       (534,798,2.35),(327,289,4.4),(158,58,6),(61,74,5.5),
       (355.8,631,2.75),(449,707,2.9)]
for i,(u,v,r) in enumerate(lands):
    x,y=xy(u,v)
    rod('Abutment_%02d'%i,'plate',(x,y,854),(x,y,916),r*SX,1.2,'Harp',r*SX*.7)
include('finish')
include('pinblock')
lay=dict(keys=keys,ports=ports,apron=apron,legs=legs,web=web,bell=bell,field=field,lands=lands,
         desk=desk,stops=pedal_stations,damper_heads=damper_heads,cup=cup)
(OUT/'layout.json').write_text(json.dumps(lay))
