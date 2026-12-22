"""Warm side-lit portrait in the palette of the supplied low camera view."""
floor_mat=materials['floor'];floor_nodes=floor_mat.node_tree.nodes
floor_bs=floor_nodes.get('Principled BSDF')
floor_bs.inputs['Base Color'].default_value=(.055,.037,.035,1)
floor_bs.inputs['Roughness'].default_value=.74
dusk=(.035,.021,.023,1)
floor_nodes.get('Emission').inputs[0].default_value=dusk
for node in S.world.node_tree.nodes:
    if node.type=='BACKGROUND' and node!=W:node.inputs[0].default_value=dusk
for light in bpy.data.lights:
    if light.name in ('Backlight','North strip','North sliver','Ceiling silk'):light.energy*=.57
    if light.name=='Interior bounce':light.energy*=1.4
    if light.name=='Short key':light.energy*=.7
    light.color=(1.,.879,.77)
softbox('Brass kicker',(-2.4,2.74,1.82),(.1,.15,.68),(.08,1.45),67,(1,.75,.49))
softbox('Fallboard glow',(-2.36,-1.4,1.27),(.43,.1,.86),(.54,.86),41,(1,.81,.72))
softbox('Skirt strip',(-2.42,-1.68,.94),(.05,.39,.34),(.061,2.38),41,(1,.896,.84))
softbox('Touch',(1.65,-.52,.93),(.22,.46,.124),(.35,.52),14,(1,.83,.57),0)
flag('Case line',2.85,3.48,.52,.185,3.4,3.85,stripe)
flag('Flute',3.38,2.75,.61,.075,3.3,2.4,gradient)
flag('Corner silk',-3.32,-.67,.79,.33,3.2,1.7,gradient)
