"""The four pianos. All of them start from the survey of drawing.py.

MAKE chooses one, and the CFX of the survey is the default. `reshape.py` moves
the finished surfaces to the outer dimensions of the others. The keys are the
same standard ones on every piano, so only their number differs.
"""
import os
from pathlib import Path

name=os.getenv('MAKE','yamaha')

yamaha=dict(
    first=21,singles=8,pairs=5,
    # Half the width of the case, the length, and how far the treble side of
    # the tail moves out, in millimetres.
    half=800,length=2750,tail=0,
    # Inner ends of the bass and treble half behind the keys: pairs of the
    # survey and the finished position.
    span=(),
    ports=[(254,110,19.7),(284.5,194,17.4),(298,271,15.3),(313,369,15.1),
           (325,452,14.6),(347,528,13.7),(381.7,596.5,13.5),(431,654,12.3)],
    looks={},
)
steinway=dict(yamaha,
    half=784,length=2740,tail=-22,
    # A row of openings that shrinks steadily towards the treble.
    ports=[(258,118,16.8),(280,176,16.2),(294,240,15.4),(303,304,14.8),(313,369,14.2),
           (323,432,13.6),(337,494,13.),(359,551,12.4),(392,604,11.8),(434,652,11.2)],
    looks=dict(
        plate=((.80,.445,.135),.30,.86),
        rim=((.040,.0075,.0022),(.185,.050,.013)),
        spruce=((.50,.262,.092),(.83,.545,.262)),
        felt=(.17,.004,.006),
        damper=(.0032,.0030,.0034),
    ),
)
fazioli=dict(yamaha,
    half=785,length=2780,tail=-48,
    ports=[(262,136,21.5),(294,240,18.8),(311,340,17.),(325,438,15.6),(351,532,14.4),(408,628,13.2)],
    looks=dict(
        plate=((.90,.50,.235),.235,.88),
        rim=((.20,.072,.018),(.47,.215,.065)),
        spruce=((.60,.315,.115),(.90,.625,.33)),
        felt=(.23,.010,.006),
        damper=(.0032,.0030,.0034),
        brass=(.95,.60,.17),
    ),
)
bosendorfer=dict(yamaha,
    first=12,singles=16,pairs=10,
    half=840,length=2900,tail=55,
    span=((-390,-347),),
    ports=[(256,120,15.5),(287,206,14.6),(302,292,13.8),(316,378,13.),(330,462,12.4),(361,554,11.8),(424,644,11.)],
    looks=dict(
        plate=((.70,.375,.120),.33,.83),
        rim=((.012,.0035,.0016),(.060,.016,.0055)),
        spruce=((.56,.335,.150),(.88,.66,.40)),
        felt=(.035,.045,.16),
        damper=(.0032,.0030,.0034),
    ),
)
MAKE=dict(yamaha=yamaha,steinway=steinway,fazioli=fazioli,bosendorfer=bosendorfer)[name]
# Keys, and how many of them lie below the A0 of the survey.
FIRST=MAKE['first'];MORE=21-FIRST;KEYS=109-FIRST;WOUND=22+MORE;SINGLES=MAKE['singles'];DOUBLES=SINGLES+MAKE['pairs']
WIRES=SINGLES+2*MAKE['pairs']+3*(KEYS-DOUBLES)
BANKS=[(0,SINGLES),(SINGLES,WOUND),(WOUND,WOUND+27),(WOUND+27,WOUND+45),(WOUND+45,KEYS)]
# Half the width of the keyboard with its 23.75 mm naturals.
KEYBOARD=(52+[0,5][MORE==9])*23.75/2
WIDER=MAKE['half']-800

def folder(base):
    """Working files of the other pianos live in a folder below the CFX."""
    return Path(base) if name=='yamaha' else Path(base)/name

# Target and width of the two cameras. Larger pianos stand further away.
zoom=max(1,MAKE['half']/800)
VIEW_SIDE=((-.116,1.085*MAKE['length']/2750,.66),4.14*max(zoom,MAKE['length']/2750))
VIEW_FRONT=((0,.472,.842),2.075*zoom)
def between(x,knots):
    if x<=knots[0][0]:return x+knots[0][1]-knots[0][0]
    for (a,b),(c,d) in zip(knots,knots[1:]):
        if x<=c:return b+(x-a)*(d-b)/(c-a)
    return x+knots[-1][1]-knots[-1][0]
def smooth(t):
    t=min(1,max(0,t));return t*t*(3-2*t)
# At the keys: end blocks between the keyboard and the arms of the case.
side=[(617.5,KEYBOARD),(620,KEYBOARD+2.5),(712,712+WIDER),(767,767+WIDER),(800,800+WIDER)]
FRONT=[(-a,-b) for a,b in side[::-1]]+side
BACK=[(-800,-800-WIDER),(-738,-738-WIDER),*MAKE['span'],(738,738+WIDER),(800,800+WIDER)]
def across(x,y):
    t=smooth((y-262)/40)
    return between(x,FRONT)*(1-t)+between(x,BACK)*t
def along(y):
    return y+max(0,y-800)*(MAKE['length']-2750)/1950
def warp(x,y):
    """A point of the survey in the plan of this piano."""
    out=MAKE['tail']*smooth((y-1450)/950)*(x+800)/950
    return across(x,y)+out,along(y)
def survey_x(x,y):
    """The inverse of `across`."""
    a,b=-900.,900.
    for _ in range(40):
        m=(a+b)/2
        if across(m,y)<x:a=m
        else:b=m
    return (a+b)/2
