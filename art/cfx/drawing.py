"""Working survey grid for the supplied overhead photograph.

Numbers here are plan landmarks. Correct the slight skew of the bass side,
and use the published case dimensions for the plan scale. The keyboard nose
and rim have distinct widths. Nothing from the photos is used as a texture.
"""
from math import hypot
SX=1600/550
SY=2750/979
def xy(u,v):
    return ((u-294+.0103*(940-v))*SX,(990-v)*SY)
def xy3(u,v,z):
    return (*xy(u,v),z)
def path(*args):
    """Two coordinates give a corner. Six plus a count give a tangent span."""
    pts=[]
    for a in args:
        if len(a)==2:
            pts.append(xy(*a))
        else:
            x,y,u,v,h,k,n=a
            curve(pts,xy(x,y),xy(u,v),xy(h,k),n)
    if len(pts)>1 and dist(pts[0],pts[-1])<.01:pts.pop()
    return pts
def traced_edge():
    # The rim widens into the treble shoulder before the long concave waist.
    p=[(800,236),(800,807)]
    curve(p,(800,968),(677,966),(513,1097),23)
    curve(p,(310,1256),(281,1500),(245,1774),27)
    curve(p,(220,1965),(205,2240),(151,2461),22)
    curve(p,(99,2670),(-68,2750),(-346,2750),21)
    curve(p,(-641,2750),(-800,2686),(-800,2455),22)
    p.append((-800,236))
    return p

# The full upper casting is a single silhouette. Each junction opens into the
# next with tangential cubic transitions. The tail forks into two narrow ribs above the lower ledge.
def skeleton():
    web=path(
        (45,900),(48,874,49,852,52,834,6),(53,825),
        (68,687,93,508,111,386,16),
        (114.5,360,114.8,342,112,315,10),(100,200),
        # Two arms rise from the rear flange. The shelf and curved brow
        # between them belong to the lower bell rather than the top rib.
        (94,153,72,103,53.7,73.3,21),(50,67.3,56.75,62.3,60.35,68.45,10),
        (79.5,97,90.4,118,98,139,15),
        (100.4,146,101.5,148,110,148,7),(131,148),
        (138,148,140.2,146,141.4,138,7),
        (147,103,152.1,69,156,42.8,17),
        (157,35.8,165.4,35.4,164.6,42.8,12),
        (149.6,165,136,247,123,321,20),(120,339,120,354,124,382,10),
        (136,481,158,612,170,716,16),
        (171.5,736,177.6,737,182,716,9),
        (198,637,220,534,240,444,16),
        (254,379,273,340,328,285,18),
        (333,279,339,284,333,290,6),
        (284,340,260,382,247,445,18),
        (224,553,196,679,182,749,14),
        (179,767,178,785,179,804,7),
        (179,810,183,811,190,810,5),
        (240,804,291,796,337,794,12),
        (347,793.5,348,793,348.4,782,6),(352.95,628),
        (353.1,609,360.2,608,359.7,628,12),(354.7,781),
        (354.5,791,356,793,364,793,5),
        (393,792.6,409,792.4,430,792.5,6),
        (440,792.6,441.7,791,442,781,6),(446.1,700),
        (446.6,684,453,684,452.6,700,12),(447.7,781),
        (447.2,790,448,792.7,458,792.9,6),(534,794),
        (536,794,536,802,534,802,6),(457,801),
        (448,801,446.8,802,446.4,814,6),(444.4,868),
        (444,886,450,892,451,896,6),(450,899,448,900,443,900,4),
        (432,900),(429,896,436,887,437,871,7),(440.5,812),
        (441,802,439,800.5,428,800.5,6),(365,801.3),
        (355.5,801.5,354,803,353.7,814,6),(351,875),
        (351,887,357,892,357,897,6),(356,900,352,900,347,900,4),
        (337,900),(337,895,344,888,344.5,873,6),(346.9,813),
        (347.4,804,345,802,336,802,5),
        (292,803,240,812,190,818,14),
        (181,819,179,821,179.6,832,6),
        (180,855,184,878,189,895,8),(190,900,187,901,183,901,5),
        (147,901),(144,901,142,899,143,895,5),
        (151,875,157,850,161,830,8),(163,822,160,821,152,822,6),
        (112,827,93,830,68,831,9),(62,831,60,833,59,842,5),
        (57,862,58,886,63,894,6),(65,899,62,900,59,900,5))
    eye=path((104,199),(101,171,142,169,138,199,16),
             (122.5,304),(121.3,313,116.5,313,115.5,304,7),(104,199))
    span=path((61,813),(75,684,95,537,114.6,410,18),
              (116.5,396,119.2,396,121.6,410,8),
              (135,515,152,632,165.7,739,17),
              (168,759,167,779,164,801,7),(163,810,162,812,153,813,7),
              (121,817,91,821,69,822,10),(62,822,60.5,820,61,813,5))
    return [web,eye,span]

# The ninth position is a small cup, distinct from the eight open ports.
def port_layout():
    return [xy3(u,v,r*SX) for u,v,r in [
        (254,110,19.7),(284.5,194,17.4),(298,271,15.3),(313,369,15.1),
        (325,452,14.6),(347,528,13.7),(381.7,596.5,13.5),(431,654,12.3)]]
def soundboard_lip():
    return path((532,762),(454,750,333,668,268,536,20),
                (246,494,233,465,250,410,12),(263,365,257,352,246,315,10),
                (230,231,201,146,153,139,18),
                (144,138,140,147,130,154,5),(105,154),
                (95,151,88,105,76,95,10),(62,84))
def front_curve(u):
    # Bearing bar at the front follows the scale break.
    if u<171:return 829-.096*(u-52)
    t=max(0,min(1,(u-171)/180))
    return 815-18*(2*t-t*t)-1.3*max(0,(u-351)/180)
def braid_y(u):
    if u<170:
        t=(u-49)/121
        return 873+12*t-51*t*t
    if u<352:
        t=(u-170)/182
        return 882-141*t+83*t*t-11*t*t*t
    t=(u-352)/182
    return 813-8*t+10*t*t

# The four arms turn down into the tuning field. Split the tracing in an
# almost straight part of each stem. The loft shares this edge with the bar.
def stations(web):
    outline=web[0]
    heels=[]
    for name,u,start,end,centre,radius in [
        ('Return',54,842.5,900,54.4,6.3),
        ('Bass',170,829,900,165.5,22.4),
        ('Tenor',350,815,900,347.7,8.6),
        ('Treble',444,815,900,441.1,8.4),
    ]:
        y=xy(u,start)[1]
        cut=[]
        new=[]
        def beyond(p):
            return p[1]<y and abs(p[0]-xy(u,start)[0])<30*SX
        for a,b in zip(outline[-1:]+outline[:-1],outline):
            if beyond(a)!=beyond(b):
                t=(y-a[1])/(b[1]-a[1])
                p=(a[0]+(b[0]-a[0])*t,y)
                cut.append(p[0])
                new.append(p)
            if not beyond(b):new.append(b)
        assert len(cut)==2 and min(cut)<xy(u,start)[0]<max(cut), (name,cut)
        heels.append(dict(name=name,y=y,left=min(cut),right=max(cut),
                          front=xy(centre,end)[1],x=xy(centre,end)[0],width=radius*SX))
        outline=new
    return [outline,*web[1:]],heels

def ease(t):
    t=max(0,min(1,t))
    return t*t*(3-2*t)

def flared_section(stem,t):
    """Width, datum and crown at a fraction of the travel to the keyboard."""
    a,b=stem['left'],stem['right']
    y=stem['y']+(stem['front']-stem['y'])*t
    bass=stem['name']=='Bass'
    mid=(a+b)/2
    x=mid+(stem['x']-mid)*t
    r=(b-a)/2
    if bass:
        r+=(stem['width']-r)*(.54*t+.46*t*t)
    else:
        r+=(stem['width']-r)*ease((t-.68)/.32)
    # Keep the underside clear of the speaking wires near the bar.
    base=854+62*(1-t)**(5 if bass else 3)+.04*t
    crown=953.015-88.015*ease((t-.075)/.843)**1.79
    return x,y,r,base,crown

def flute(stem,t,s):
    """Depth below the two crests. The channel opens towards the player."""
    if stem['name']!='Bass':return 0.
    _,_,_,base,z=flared_section(stem,t)
    depth=(z-base-5.4)*ease((t-.045)/.53)
    return depth*max(0,1-abs(s)**(2.25+3.7*ease(t/.64)))**2
