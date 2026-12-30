"""The winding and plain-wire fields cross in separate horizontal planes."""
def sample(points,u):
    for a,b in zip(points,points[1:]):
        if u<=b[0]:
            t=(u-a[0])/(b[0]-a[0])
            return tuple(p+t*(q-p) for p,q in zip(a[1:],b[1:]))
    return points[-1][1:]
bass=[(0,105,144),(7,135,134),(8,159,146),(11,195,172),(14,217,212),
      (17,234,263),(19,245,310),(21,253,362)]
discant=[(22,109,202),(25,128,249),(30,153,311),(34,171,363),
         (38,197,413),(44,244,502),(49,284,565),
         (55,330,620),(61,374,664),(68,423,702),(74,457,721),(81,494,740),(87,529,752)]
if MORE:
    # Nine more courses share the bass bridge. The case is wider there.
    bass=[(0,100,146),(15,134,134),(16,157,146),(20,195,172),(23,217,212),
          (26,234,263),(28,245,310),(30,253,362)]
start=[(0,57),(7,92),(12,117),(21,160),(22,183),(49,342),
       (50,359),(66,436),(67,452),(87,530)]
if MORE:
    start=[(0,52),(30,160)]+[(k+MORE,u) for k,u in start[4:]]
    discant=[(k+MORE,u,v) for k,u,v in discant]
wires=[];runs=[];pins=[];courses=[];damper_heads=[]
def shaft(k):
    u,=sample(start,k)
    return u,front_curve(u)-.4
for k in range(KEYS):
    num=1 if k<SINGLES else 2 if k<DOUBLES else 3
    wound=k<WOUND;b=k-MORE
    u,v=shaft(k)
    h,l=sample(bass if wound else discant,k)
    z=892 if wound else 869
    x,y=xy(u,v);x2,y2=xy(h,l)
    r=(2.05-.0477*k if MORE else 1.69-.051*k) if wound else .52-.0018*(b-22)
    inc=6.4 if num==2 else 3.68 if wound else 2.58 if b<38 else 3.2
    for i in range(num):
        gap=(i-(num-1)/2)*inc
        p=(x+gap,y,z);q2=(x2+gap,y2,z)
        n='Wire_%03d_%d'%(k+FIRST,i+1)
        rod(n,'copper' if wound else 'steel',p,q2,r,0,'Strings')
        wires.append([n,p,q2,r,k])
        # Three staggered rows of tuning pins either side of each break.
        q=u+gap/SX
        if wound:
            q=61.6+(q-start[0][1])*80.752/(160-start[0][1])
        elif b<50:
            q=192+(q-183)*.92
        elif b<67:
            q=360+(q-359)*.958
        else:
            q=451+(q-452)*.951
        # Leave the narrow central stay its own aisle between courses.
        if 31<=b<=36:q+=(-1 if b<35 else 1)*(2-abs(b-34.5)*.62)
        f=braid_y(q)
        yy=min(896,f+(12 if wound else 15)+i*4.8)
        if k<SINGLES:yy=886+(k%2)*5
        pins.append(xy3(q,yy,854))
    runs.append([[x,y,z],[x2,y2,z],num])
    courses.append([u,v,h,l])
    if b>=68:continue
    pv=(768+(u-70)*.04 if wound else 772+(u-182)*.025)
    mid=xy(0,pv)[1]
    half_len=(46-15*k/(68+MORE)) if wound else (33-16*(b-22)/45)
    dx=(x2-x)/(y2-y)
    m=x+(mid-y)*dx
    w=5.5 if wound else 4.55
    pts=[(m+dx*t+q,mid+t) for q,t in [(-w,-half_len),(w,-half_len),(w,half_len),(-w,half_len)]]
    slab('Damper_%03d'%(k+FIRST),'ebony',pts,z+3,17,1,'Damper heads')
    damper_heads.append([m,mid,z,dx,w,half_len])
assert len(wires)==len(pins)==WIRES
(OUT/'strings.json').write_text(json.dumps(dict(wires=wires,runs=runs,pins=pins,courses=courses)))
