"""Strings for the cutaway action view. Run by casting.py before stringwork.py.

The front ends move sideways until the strings stand at an even distance behind
the keys, with one narrow break for each strut. The ends at the bridge stay.
"""
from makes import warp,survey_x,along
narrow=.91 # as in motion.py
breaks=[MORE+k for k in (22,50,68)]
gap=12.
step=(2*KEYBOARD+1-gap*len(breaks))/(KEYS-1)
heads={i:h for i,h in enumerate(layout['damper_heads'])}
for i,(a,b,_) in enumerate(runs):
    want=(-KEYBOARD-.5+step*i+gap*sum(i>=k for k in breaks))/narrow
    # Where the hammer strikes, as in motion.py.
    strike=a[1]+min((b[1]-a[1])/8.2,heads[i][1]-heads[i][5]-17-a[1] if i in heads else 26)
    part=(strike-a[1])/(b[1]-a[1])
    # The strings are laid out in the survey, and end up in the finished case.
    end=warp(b[0],b[1]);part=(along(strike)-along(a[1]))/(along(b[1])-along(a[1]))
    move=survey_x((want-end[0]*part)/(1-part),a[1])-a[0]
    for w in scale['wires']:
        if w[4]==i:w[1][0]+=move
    a[0]+=move
    if i in heads:
        h=heads[i]
        h[0]+=move*(b[1]-h[1])/(b[1]-a[1])
        h[3]=(b[0]-a[0])/(b[1]-a[1])
