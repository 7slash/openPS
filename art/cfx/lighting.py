"""Continuous cyclorama with independent reflected strip lights for black lacquer."""
bg=(.39,.396,.415,1)
nd=S.world.node_tree.nodes;lk=S.world.node_tree.links.new
far=nd.new('ShaderNodeBackground');far.inputs[0].default_value=bg
mix=nd.new('ShaderNodeMixShader')
lk(nd.new('ShaderNodeLightPath').outputs['Is Camera Ray'],mix.inputs[0])
lk(W.outputs[0],mix.inputs[1]);lk(far.outputs[0],mix.inputs[2]);lk(mix.outputs[0],nd.get('World Output').inputs[0])
m=materials['floor']
nd=m.node_tree.nodes;lk=m.node_tree.links.new
r=nd.new('ShaderNodeVectorMath');r.operation='LENGTH'
lk(nd.new('ShaderNodeNewGeometry').outputs['Position'],r.inputs[0])
factor=nd.new('ShaderNodeMapRange');factor.interpolation_type='SMOOTHSTEP'
factor.inputs['From Min'].default_value=2.7;factor.inputs['From Max'].default_value=8
lk(r.outputs[1],factor.inputs[0])
far=nd.new('ShaderNodeEmission');far.inputs[0].default_value=bg
mix=nd.new('ShaderNodeMixShader')
lk(factor.outputs[0],mix.inputs[0]);lk(nd['Principled BSDF'].outputs[0],mix.inputs[1]);lk(far.outputs[0],mix.inputs[2])
lk(mix.outputs[0],nd['Material Output'].inputs[0])
def flag(name,x,y,z,w,h,power,profile):
    m=shader(name,(.12,.12,.12));nd=m.node_tree.nodes;lk=m.node_tree.links.new
    color=nd.new('ShaderNodeValToRGB');ramp=color.color_ramp;ramp.interpolation='EASE'
    ramp.elements.remove(ramp.elements[1])
    for idx,(pos,level) in enumerate(profile):
        node=ramp.elements.new(pos) if idx else ramp.elements[0]
        node.color=(.92*level,.956*level,level,1)
    sep=nd.new('ShaderNodeSeparateXYZ')
    lk(nd.new('ShaderNodeTexCoord').outputs['Generated'],sep.inputs[0]);lk(sep.outputs[0],color.inputs[0])
    em=nd.new('ShaderNodeEmission');em.inputs[1].default_value=power
    lk(color.outputs[0],em.inputs[0]);lk(em.outputs[0],nd['Material Output'].inputs[0])
    o=mesh(name,[(-w*500,0,-h*500),(w*500,0,-h*500),(w*500,0,h*500),(-w*500,0,h*500)],[(0,1,2,3)],name,'Reflection cards')
    o.location=(x,y,z);o.rotation_euler.z=atan2(-x,y-1)
    o.visible_camera=o.visible_diffuse=o.visible_shadow=o.visible_transmission=o.visible_volume_scatter=False
    o.display_type='WIRE'
gradient=[(0,0),(.38,.13),(.89,1),(.91,.04),(.98,.03),(1,0)]
flag('Window bank',-3.8,3.05,.8,2.5,5,4.3,gradient)
flag('Soft end',-1.2,5,.9,1.65,4,1.75,gradient)
flag('Bent side',3.7,2.03,.65,1.7,4.5,1.65,gradient)
flag('Treble strip',3.61,3.24,.5,.20,3.5,2.78,gradient)
flag('Bass strip',-3.35,-2.15,.78,2.1,4.5,1.3,gradient)
flag('Fallboard strip',.88,-3.4,.9,1.95,4.5,.39,gradient)
flag('Key reflection',3.7,-2,.8,1.6,4.5,2.35,gradient)
# A ribbon of window light follows the concave rim.
stripe=[(0,0),(.04,.78),(.32,1),(.59,.35),(1,.0)]
flag('Window',1.5,4.9,.8,.59,4.6,3.65,stripe)
flag('Mullion',.61,4.87,.8,.24,4.6,5,stripe)
flag('Turn',3.05,4.3,.8,.19,4.6,4.5,stripe)
flag('Return',4.3,.04,.4,.65,3.5,7,gradient)
flag('Spine edge',-4.8,1.05,.6,1.3,4,1.6,gradient)
flag('High kicker',-.46,-4,1.1,.26,2.4,2.2,gradient)
flag('Camera high',-3.7,-1.55,2.4,.85,3.1,3.4,stripe)
softbox('Cast highlight',(-.15,2.72,3.8),(0,1,.9),(2.6,.19),74,(1,.91,.8))
softbox('Keyboard high',(-3.3,-.8,2.1),(0,.1,.75),(.18,2.9),41,(.93,.98,1))
softbox('Interior bounce',(1.46,1.74,1.95),(-.21,1.24,.89),(.7,1.45),50,(1,.88,.7),0)
# Fine casting stipple and satin key grain, all produced from metric coordinates.
def relief(name,period,strength,height):
    m=materials[name];nd=m.node_tree.nodes;link_nodes=m.node_tree.links.new
    t=nd.new('ShaderNodeTexNoise');t.inputs['Scale'].default_value=1/period;t.inputs['Detail'].default_value=2.25
    link_nodes(nd.new('ShaderNodeTexCoord').outputs['Object'],t.inputs['Vector'])
    normal=nd.new('ShaderNodeBump');normal.inputs['Strength'].default_value=strength;normal.inputs['Distance'].default_value=height
    link_nodes(t.outputs['Fac'],normal.inputs['Height']);link_nodes(normal.outputs['Normal'],nd['Principled BSDF'].inputs['Normal'])
relief('plate',.0019,.28,.00021)
relief('brass',.00072,.145,.000039)
relief('felt',.0013,.72,.00037)
relief('satin',.00085,.17,.00004)
relief('ebony',.00055,.12,.000056)
# The plate's rolled mouths and the soundboard underneath them receive less
# skylight. Use object-space contact shading on those two materials only.
def contact_material(label,reach,dark):
    m=materials[label]
    nodes=m.node_tree.nodes;wire=m.node_tree.links.new
    bs=nodes['Principled BSDF'];port=bs.inputs['Base Color']
    ao=nodes.new('ShaderNodeAmbientOcclusion');ao.inputs['Distance'].default_value=reach;ao.samples=6
    fac=nodes.new('ShaderNodeValToRGB')
    fac.color_ramp.elements[0].position=.12;fac.color_ramp.elements[1].position=.865
    fac.color_ramp.elements[0].color=(*dark,1)
    wire(ao.outputs['AO'],fac.inputs[0])
    mul=nodes.new('ShaderNodeMixRGB');mul.blend_type='MULTIPLY';mul.inputs[0].default_value=1.
    if port.is_linked:wire(port.links[0].from_socket,mul.inputs[1])
    else:mul.inputs[1].default_value=port.default_value
    wire(fac.outputs[0],mul.inputs[2]);wire(mul.outputs[0],port)
if os.getenv('USE_OCCLUSION'):contact_material('spruce',.148,(.19,.13,.08))
if os.getenv('USE_OCCLUSION'):contact_material('plate',.111,(.41,.32,.26))
# Very narrow white reflections distinguish wire from the blond wood below.
softbox('Wire kicker',(-1.83,1.46,2.06),(-.07,1.2,.93),(.135,2.61),23,(.91,.94,1))
softbox('Hitch side',(2.27,.63,1.71),(.06,.85,.92),(.094,2.27),17,(1,.91,.83))
# High, soft side strips put a narrow specular trace on the rolled mouldings.
softbox('Bridge side',(-2.75,1.53,2.91),(0,1.4,.87),(.205,3.1),136,(1,.9,.75))
softbox('Port edge',(2.82,2.3,2.38),(-.33,1.3,.83),(.115,2.5),98,(1,.98,.9))
