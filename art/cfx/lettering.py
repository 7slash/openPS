"""Ten individual brass letters on the polished fallboard. Original outlines,
in units of 1/100 of cap height. The round S overshoots the flat terminals.
"""
def nameplate():
    word = 'SEVENSLASH'
    # Draw the upper half of S, then use its rotational symmetry.
    s = [(70, 70), (50, 70)]
    curve(s, (49, 80), (44, 84), (35, 84))
    curve(s, (27, 84), (22, 80), (22, 74))
    curve(s, (22, 57), (71, 66), (71, 30), 14)
    curve(s, (71,10), (56,-1.3), (35,-1.3))
    curve(s, (13,-1.3), (1,10), (1,30))
    s = s[:-1] + [(71-x,100-y) for x,y in s[:-1]]
    shapes = {
        'S': s,
        'E': [(0,0),(63,0),(63,18),(21,18),(21,42),(57,42),
              (57,60),(21,60),(21,82),(62,82),(62,100),(0,100)],
        'V': [(0,100),(22,100),(39,27),(56,100),(78,100),(51,0),(27,0)],
        'N': [(0,0),(0,100),(21,100),(55,39),(55,100),(75,100),
              (75,0),(54,0),(20,61),(20,0)],
        'L': [(0,100),(21,100),(21,18),(61,18),(61,0),(0,0)],
        'A': [(0,0),(27,100),(53,100),(80,0),(58,0),(53,21),(27,21),(22,0)],
        'H': [(0,0),(21,0),(21,42),(52,42),(52,0),(73,0),
              (73,100),(52,100),(52,61),(21,61),(21,100),(0,100)],
    }
    # Slightly tighter around the oblique pairs to balance the negative space.
    spacing = [58,50,50,58,59,59,50,54,58]
    size = .214
    x = -.5 * (sum(max(u for u,v in shapes[c]) for c in word) + sum(spacing))
    front = plane([0,177,833], [1,0,0], [0,0,1])
    for i, letter in enumerate(word):
        def place(points):
            return [((x+u)*size, v*size) for u,v in points]
        counter = [place([(31,38),(49,38),(40,78)])] if letter=='A' else []
        slab(f'Inlay_{i:02}_{letter}', 'brass', place(shapes[letter]), 0, .68,
             .13, 'Fall trim', front, counter)
        x += max(u for u,v in shapes[letter])
        if i < len(spacing):
            x += spacing[i]

nameplate()
