"""Strings for the cutaway action view. Run by casting.py before stringwork.py.

The front ends move sideways until the strings stand at an even distance behind
the keys, with one narrow break for each strut. The ends at the bridge stay.
"""
narrow=.91 # as in motion.py
breaks=(22,50,68)
gap=12.
step=(1236-gap*len(breaks))/87
heads={i:h for i,h in enumerate(layout['damper_heads'])}
for i,(a,b,_) in enumerate(runs):
    want=(-618+step*i+gap*sum(i>=k for k in breaks))/narrow
    # Where the hammer strikes, as in motion.py.
    strike=a[1]+min((b[1]-a[1])/8.2,heads[i][1]-heads[i][5]-17-a[1] if i in heads else 26)
    part=(strike-a[1])/(b[1]-a[1])
    move=(want-b[0]*part)/(1-part)-a[0]
    for w in scale['wires']:
        if w[4]==i:w[1][0]+=move
    a[0]+=move
    if i in heads:
        h=heads[i]
        h[0]+=move*(b[1]-h[1])/(b[1]-a[1])
        h[3]=(b[0]-a[0])/(b[1]-a[1])
