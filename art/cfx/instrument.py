"""Studio for a dark interface. Keep the piano and its shadow on transparent film."""
# Resolve thin wires in the render itself. Give the denoiser clean normal
# and albedo passes, especially across the spruce and the wound bass strings.
S.cycles.adaptive_threshold=.004
S.cycles.adaptive_min_samples=min(64,spp)
S.cycles.filter_width=1.16
S.cycles.tile_size=1024
S.cycles.denoising_input_passes='RGB_ALBEDO_NORMAL'
S.cycles.denoising_prefilter='ACCURATE'
S.cycles.denoising_quality='HIGH'

# Narrow highlights define the legs against the dark control panel.
flag('Lyre glint',-3.05,-2.1,.34,.54,1.5,2.7,stripe)
flag('Leg glint',3.48,2.49,.45,.6,1.7,1.55,gradient)
flag('Toe light',1.91,-3.25,.38,.36,1.1,1.75,stripe)
softbox('Caster light',(1.3,-1.17,.53),(0,.26,.115),(.16,1.12),21,(1,.89,.78))
# Contact shadows on transparent film. The gradients are defined in the
# ground plane so both camera projections place them under the same feet.
def shade(name,x,y,width,depth,density,height):
    mat=shader(name,(0,0,0))
    nodes=mat.node_tree.nodes
    link_nodes=mat.node_tree.links.new
    radius=nodes.new('ShaderNodeVectorMath')
    radius.operation='DISTANCE'
    radius.inputs[1].default_value=(.5,.5,.5)
    link_nodes(nodes.new('ShaderNodeTexCoord').outputs['Generated'],radius.inputs[0])
    opacity=nodes.new('ShaderNodeMapRange')
    opacity.interpolation_type='SMOOTHSTEP'
    opacity.inputs['From Max'].default_value=.5
    opacity.inputs['To Min'].default_value=density
    opacity.inputs['To Max'].default_value=0
    link_nodes(radius.outputs['Value'],opacity.inputs[0])
    mix=nodes.new('ShaderNodeMixShader')
    link_nodes(opacity.outputs[0],mix.inputs[0])
    link_nodes(nodes.new('ShaderNodeBsdfTransparent').outputs[0],mix.inputs[1])
    black=nodes.new('ShaderNodeEmission')
    black.inputs[0].default_value=(0,0,0,1)
    link_nodes(black.outputs[0],mix.inputs[2])
    link_nodes(mix.outputs[0],nodes['Material Output'].inputs[0])
    o=mesh(name,[(x+a*width,y+b*depth,height) for a,b in [(-1,-1),(1,-1),(1,1),(-1,1)]],
           [(0,1,2,3)],name,'Studio')
    o.visible_shadow=o.visible_glossy=o.visible_diffuse=False
shade('Under case',-60,1250,1260,1710,.5,-2)
for x,y,leg in layout['legs']:
    shade(leg+' shadow',x,y,246,214,.62,-1)
    shade(leg+' contact',x,y,79,58,.91,-.2)

# The front edges of the lacquer return a horizontal strip near eye height.
# Keep it above the reflection seen by the flat vertical faces, and below
# the double reflection off the end blocks and the fallboard.
if any(n.startswith('front-') for n in names):
    def silk(name,x,y,z,w,h,power,profile):
        flag(name,x,y,z,w,h,power,profile)
        objects[name].rotation_euler.z=0
    ribbon=[(0,.04),(.09,.24),(.23,.87),(.38,.60),(.65,.10),(.91,.94),(1,.42)]
    silk('Slip edge',0,-1.32,1.21,2.42,.36,7.8,ribbon)
    silk('Crown edge',0,-.32,1.85,1.71,.25,2.45,gradient)
    for sign in (-1,1):
        name='Cheek line '+str(sign)
        silk(name,sign*1.72,.16,1.07,.47,.58,3.4,stripe)
        objects[name].rotation_euler.z=pi/2

    silk('Lower lip',0,-.104,.22,2.24,.26,2.4,ribbon)
    objects['Lower lip'].rotation_euler.x=pi/2
    silk('Rail return',0,-.67,.89,1.79,.146,3.4,ribbon)
    # Aim the closed-lid reflections along the two outside edges.
    if 'front-shut' in names:
        silk('Spine return',-1.89,4.9,3.6,.295,5.9,.79,[(0,.05),(.30,.17),(.48,.69),(.78,.10),(1,.05)])
        objects['Spine return'].rotation_euler.y=radians(-21)
        silk('Shoulder return',1.68,4.95,3.6,.215,5.75,.89,[(0,.043),(.12,.07),(.67,.39),(.78,.87),(1,.043)])
        objects['Shoulder return'].rotation_euler.y=radians(22.7)
        silk('Horizon sheen',-.64,4.66,1.19,3.08,.84,5.2,ribbon)
