"""Alternate lighting for the concert portrait. The instrument stays unchanged."""
for shader_name in ['floor','ink','brass']:
    mat=materials[shader_name];nodes=mat.node_tree.nodes
    bs=nodes['Principled BSDF']
    if shader_name=='floor':
        bs.inputs['Base Color'].default_value=(.031,.034,.043,1)
        bs.inputs['Roughness'].default_value=.55
        nodes.get('Emission').inputs[0].default_value=(.025,.031,.046,1)
    elif shader_name=='ink':
        bs.inputs['Roughness'].default_value=.038
        bs.inputs['Coat Weight'].default_value=.42
    else:bs.inputs['Roughness'].default_value=.154
for nd in S.world.node_tree.nodes:
    if nd.type=='BACKGROUND' and nd!=W:nd.inputs[0].default_value=(.025,.031,.046,1)
for l in bpy.data.lights:
    if l.name in {'North strip','North sliver','Backlight','Tall camera left'}:l.energy*=.55
    if l.name=='Interior bounce':l.energy*=1.7
    if l.name=='Short key':l.energy*=.7
softbox('Plinth light',(-2.6,3.7,2.3),(-.42,.68,1.1),(.23,3.6),168,(.96,.88,.76))
softbox('Hammer light',(-.75,-1.55,2.2),(.6,.12,.94),(.098,2.6),58,(1,.82,.67))
softbox('Foot light',(2.5,-.19,.33),(.07,.4,.12),(.37,.12),14,(1,.79,.57),0)
softbox('Rim light',(-3.9,.25,4.3),(0,1,.86),(1.4,.24),265,(.74,.87,1))
flag('Piano edge',2.46,-2.75,.9,.22,4.1,5.7,stripe)
flag('Contour',3.54,1.34,1,.11,3.4,3.6,stripe)
flag('Hinge edge',-1.4,-3.55,1.4,1.05,3.4,1.2,stripe)
map_range=materials['floor'].node_tree.nodes.get('Map Range')
map_range.inputs['From Min'].default_value=2.42
map_range.inputs['From Max'].default_value=6.6
