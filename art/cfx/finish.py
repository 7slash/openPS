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
start=[(0,57),(7,92),(12,117),(21,160),(22,183),(49,342),
       (50,359),(66,436),(67,452),(87,530)]
wires=[];runs=[];pins=[];courses=[];damper_heads=[]
def shaft(k):
    u,=sample(start,k)
    return u,front_curve(u)-.4
for k in range(88):
    num=1 if k<8 else 2 if k<13 else 3
    wound=k<=21
    u,v=shaft(k)
    h,l=sample(bass if wound else discant,k)
    z=892 if wound else 869
    x,y=xy(u,v);x2,y2=xy(h,l)
    r=1.69-.051*k if wound else .52-.0018*(k-22)
    inc=6.4 if num==2 else 3.68 if wound else 2.58 if k<38 else 3.2
    for i in range(num):
        gap=(i-(num-1)/2)*inc
        a=(x+gap,y,z);b=(x2+gap,y2,z)
        n='Wire_%03d_%d'%(k+21,i+1)
        rod(n,'copper' if wound else 'steel',a,b,r,0,'Strings')
        wires.append([n,a,b,r,k])
        # Three staggered rows of tuning pins either side of each break.
        q=u+gap/SX
        if k<22:
            q=61.6+(q-57)*.784
        elif k<50:
            q=192+(q-183)*.92
        elif k<67:
            q=360+(q-359)*.958
        else:
            q=451+(q-452)*.951
        # Leave the narrow central stay its own aisle between courses.
        if 31<=k<=36:q+=(-1 if k<35 else 1)*(2-abs(k-34.5)*.62)
        f=braid_y(q)
        yy=min(896,f+(12 if k<22 else 15)+i*4.8)
        if k<8:yy=886+(k%2)*5
        pins.append(xy3(q,yy,854))
    runs.append([[x,y,z],[x2,y2,z],num])
    courses.append([u,v,h,l])
    if k>=68:continue
    pv=(768+(u-70)*.04 if wound else 772+(u-182)*.025)
    mid=xy(0,pv)[1]
    half_len=(46-15*k/68) if wound else (33-16*(k-22)/45)
    dx=(x2-x)/(y2-y)
    m=x+(mid-y)*dx
    w=5.5 if k<22 else 4.55
    pts=[(m+dx*t+q,mid+t) for q,t in [(-w,-half_len),(w,-half_len),(w,half_len),(-w,half_len)]]
    slab('Damper_%03d'%(k+21),'ebony',pts,z+3,17,1,'Damper heads')
    damper_heads.append([m,mid,z,dx,w,half_len])
assert len(wires)==len(pins)==243
(OUT/'strings.json').write_text(json.dumps(dict(wires=wires,runs=runs,pins=pins,courses=courses)))
