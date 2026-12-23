"""An isolated neutral casting for comparisons with the bare frame photos."""
def casting_part(o):
    g=o.users_collection[0].name
    if g=='Harp':return o.name not in {'Soundboard','Recess_floor'}
    if g=='Front casting':
        return o.active_material.name in {'plate','gold edge'}
    return g in {'Port mouldings','Bridge flange','Crown carving','Cast seats','Bearing piers'}

def foundry():
    mat=shader('Unfinished iron',(.174,.177,.187),.32,.68)
    relief('Unfinished iron',.002,.25,.00027)
    if os.getenv('FOUNDRY')=='gold':mat=materials['plate']
    for o in S.objects:
        if o.type!='MESH' or o.hide_render or o.users_collection[0].name=='Reflection cards':
            continue
        if casting_part(o):
            for slot in o.material_slots:slot.material=mat
        else:o.hide_render=True
    # Place a matte sweep just below the casting so the windows read through.
    shader('Charcoal sweep',(.026,.027,.031),.8)
    box('Sweep',(0,0,782),(72000,72000,10),'Charcoal sweep',0,'Studio')
    for light in bpy.data.lights:
        light.color=(.985,.99,1.)
        if light.name in ('Short key','Ceiling silk'):light.energy*=.48
    softbox('Raking light',(-1.9,2.98,2.1),(-.36,.43,.89),(1.6,.41),104)
