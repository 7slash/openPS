"""Render the exported SolidCraft assembly in a procedural studio. No external assets."""
import bpy, bmesh, os, sys, json, math, time, struct, random
from mathutils import Vector,Matrix,Euler
from math import sin,cos,tan,sqrt,atan2,radians,pi,dist,hypot
from pathlib import Path
from bpy_extras.object_utils import world_to_camera_view
V=Vector
root=Path.cwd()
sys.path[:0]=[str(root/'art/cfx')]
from makes import *
make=name
work=folder(root/'target/cfx2')
dest=folder(root/'dist/cfx2');dest.mkdir(parents=True,exist_ok=True)
sys.path.append(str(root/'target/cfx2/python')) # OpenCV, installed by jobs.py
src=root/'art/cfx'
args=sys.argv[sys.argv.index('--')+1:]
stage=int(args[0]); names=args[1].split(','); pixels=int(args[2]); spp=int(args[3])
base=work/('piano'+str(stage))
meta=json.loads(base.with_suffix('.parts').read_text())
layout=json.loads((work/'layout.json').read_text())
P=meta['parts']
bpy.ops.wm.read_factory_settings(use_empty=True)
S=bpy.context.scene
S.render.engine='CYCLES'
S.cycles.samples=spp
S.cycles.max_bounces=7; S.cycles.glossy_bounces=4;S.cycles.diffuse_bounces=3
S.cycles.use_denoising=True;S.cycles.adaptive_threshold=.015 if spp>20 else .049
S.cycles.sample_clamp_indirect=5.0
S.render.resolution_percentage=100
S.render.image_settings.file_format='PNG';S.render.image_settings.color_mode='RGBA'
S.render.image_settings.color_depth='8'
S.render.film_transparent=False
S.render.use_persistent_data=True
S.view_settings.view_transform='AgX'
S.view_settings.look='AgX - Medium High Contrast'
S.view_settings.exposure=-.17
S.world=bpy.data.worlds.new('Studio dome')
S.world.use_nodes=True
W=S.world.node_tree.nodes.get('Background')
W.inputs[0].default_value=(.098,.110,.136,1)
W.inputs[1].default_value=.36
if not os.getenv('NO_GPU'):
    prefs=bpy.context.preferences.addons['cycles'].preferences
    # Apple, Nvidia, AMD and Intel. Blender offers only what it was built with.
    for kind in ('METAL','OPTIX','CUDA','HIP','ONEAPI'):
        try:
            prefs.compute_device_type=kind;prefs.refresh_devices()
        except Exception:continue
        cards=[d for d in prefs.devices if d.type==kind]
        if cards:
            for d in prefs.devices:d.use=d.type==kind
            S.cycles.device='GPU'
            print('Device',kind,cards[0].name,flush=True)
            break
    else:print('Device CPU',flush=True)
collections={}; materials={};objects={}
def group(n):
    if n not in collections:
        c=bpy.data.collections.new(n); S.collection.children.link(c);collections[n]=c
    return collections[n]
def link(name,data,g):
    obj=bpy.data.objects.new(name,data);group(g).objects.link(obj);objects[name]=obj
    return obj
def shader(name,rgb,rough=.27,metal=0,coat=0,coatrough=.065):
    mat=bpy.data.materials.new(name);materials[name]=mat
    mat.use_nodes=True;mat.diffuse_color=(*rgb,1)
    bs=mat.node_tree.nodes.get("Principled BSDF")
    for k,v in [('Base Color',(*rgb,1)),('Metallic',metal),('Roughness',rough),('Coat Weight',coat),('Coat Roughness',coatrough)]:
        bs.inputs[k].default_value=v
    return mat
shader("ink",(.00135,.0015,.00197),.047,.01,.32,.022)
# Polished fallboard shows a dark, distinct mirror of the keyboard.
shader("fallboard",(.0012,.00134,.00155),.042,0,.46,.027)
shader("satin",(.0043,.0046,.0052),.34,.025,.02,.18)
shader("shadow",(.0025,.0022,.003),.68)
shader("ebony",(.0035,.00325,.00310),.285,.01,.13,.245)
shader("ivory",(.801,.774,.707),.263,0,.13,.185)
plate=MAKE['looks'].get("plate",((.875,.398,.187),.259,.847))
shader("plate",*plate,.205,.155)
shader("brass",MAKE['looks'].get("brass",(.90,.521,.153)),.172,.91,.27,.11)
shader("steel",(.39,.42,.44),.189,.96,.135)
shader("nickel",(.466,.425,.358),.145,.89,.2)
shader("copper",(.526,.211,.09),.21,.92,.16)
shader("felt",MAKE['looks'].get("felt",(.215,.002,.007)),.87)
shader("umber",(.034,.008,.004),.315,.02,.24)
shader("graphite",(.032,.035,.04),.268,.76,.2)
shader("trim",(.009,.008,.0085),.12,.48,.4)
shader("floor",(.263,.269,.285),.59)
def grain(matname,c1,c2,stretch,rough,coat):
    m=shader(matname,c1,rough,0,coat,.135)
    nd=m.node_tree.nodes;lk=m.node_tree.links.new
    tex=nd.new('ShaderNodeTexCoord');scale=nd.new('ShaderNodeVectorMath');scale.operation='MULTIPLY';scale.inputs[1].default_value=stretch
    if matname=='spruce':
        rotate=nd.new('ShaderNodeVectorRotate')
        rotate.rotation_type='Z_AXIS'
        rotate.inputs['Angle'].default_value=radians(-35.5)
        lk(tex.outputs['Object'],rotate.inputs[0]);lk(rotate.outputs[0],scale.inputs[0])
    else:lk(tex.outputs['Object'],scale.inputs[0])
    noise=nd.new('ShaderNodeTexNoise');noise.inputs['Scale'].default_value=1;noise.inputs['Detail'].default_value=3
    lk(scale.outputs[0],noise.inputs[0])
    ramp=nd.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].color=(*c1,1);ramp.color_ramp.elements[1].color=(*c2,1)
    ramp.color_ramp.elements[0].position=.25;ramp.color_ramp.elements[1].position=.74
    lk(noise.outputs[0],ramp.inputs[0]);lk(ramp.outputs[0],nd['Principled BSDF'].inputs['Base Color'])
grain('wood',*MAKE['looks'].get('rim',((.021,.003,.0008),(.15,.029,.007))),(4,3,137),.22,.5)
grain('spruce',*MAKE['looks'].get('spruce',((.465,.253,.098),(.846,.590,.320))),(740,4,4),.43,.085)
grain('key front',(.579,.528,.43),(.717,.682,.592),(8,7,1450),.31,.1)
grain('ebony pore',(.00087,.00065,.00052),(.0084,.0072,.0067),(2140,38,1960),.24,.13)
shader('key side',(.129,.112,.082),.56)
def mesh(name,verts,faces,mat,g,bev=0,smooth=True,clean=False):
    data=bpy.data.meshes.new(name)
    data.from_pydata([tuple(i*.001 for i in p) for p in verts],[],faces)
    data.materials.append(materials[mat]);data.update()
    bm=bmesh.new();bm.from_mesh(data)
    if clean:
        bmesh.ops.remove_doubles(bm,verts=bm.verts[:],dist=.0000003)
        # Keep the vertices bounding each planar region. Collapsing them
        # can fold cap triangles back over the face near the drilled ports.
        bmesh.ops.dissolve_limit(bm,angle_limit=.00035,verts=bm.verts[:],edges=bm.edges[:])
    if smooth:
        for f in bm.faces:f.smooth=True
        for e in bm.edges:
            if e.calc_face_angle(0.)>radians(26):e.smooth=False
    bm.to_mesh(data);bm.free()
    o=link(name,data,g)
    if bev:
        m=o.modifiers.new('Polished arris','BEVEL');m.width=bev*.001;m.segments=4;m.limit_method='ANGLE'
        m.angle_limit=radians(27);m.harden_normals=True;m.use_clamp_overlap=True
        w=o.modifiers.new('Surface normals','WEIGHTED_NORMAL');w.keep_sharp=True;w.weight=45
    return o
def cad():
    verts=[];faces=[];name=None;off=1
    def finish():
        if name.startswith(('Damper_', 'Bass_bridge', 'Treble_bridge')):return
        a=P[name]
        mat='ebony pore' if name.startswith('Sharp_') else a['mat']
        if name=='Fallboard':mat='fallboard'
        # The removable prop and its mounting shoe come off together in plan.
        group='Stay' if name in ('Stick_socket','Prop_corbel') else a['group']
        part=mesh(name,verts,faces,mat,group,a['bevel'],True,True)
        if a['mat']=='ebony' and name.startswith(('Natural_','Lip_')):part.data.materials[0]=materials['ebony pore']
        elif name.startswith(('Natural_', 'Lip_')):
            part.data.materials.append(materials['key front'])
            part.data.materials.append(materials['key side'])
            for facet in part.data.polygons:
                if facet.normal.y<-.95:facet.material_index=1
                elif abs(facet.normal.x)>.95:facet.material_index=2
    for line in base.with_suffix('.obj').open():
        if line.startswith('o '):
            if name: finish()
            name=line[2:].strip()
            off+=len(verts);verts=[];faces=[]
        elif line.startswith('v '): verts.append(tuple(map(float,line.split()[1:4])))
        elif line.startswith('f '):faces.append(tuple(int(x.split('/')[0])-off for x in line.split()[1:]))
    finish()
cad()
print('Built',len(objects),'CAD solids',flush=True)
def box(name,xyz,dims,mat,bev=1,g='Fine details',rot=None):
    center=V(xyz)
    v=[V((x*dims[0]/2,y*dims[1]/2,z*dims[2]/2)) for z in [-1,1] for x,y in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    if rot:v=[Euler(rot).to_matrix()@p for p in v]
    return mesh(name,[p+center for p in v],[(0,3,2,1),(4,5,6,7)]+[(i,(i+1)%4,(i+1)%4+4,i+4) for i in range(4)],mat,g,bev)
def point(o,target):o.rotation_euler=(V(target)-o.location).to_track_quat('-Z','Y').to_euler()
def softbox(name,loc,target,size,power,color=(1,1,1),spec=1):
    data=bpy.data.lights.new(name,type='AREA');data.shape='RECTANGLE';data.size=size[0];data.size_y=size[1]
    data.energy=power;data.color=color
    obj=link(name,data,'Studio');obj.location=loc;point(obj,target)
    if spec==0:obj.visible_glossy=False
    return obj
floor=box('Studio floor',(0,0,-28),(180000,180000,55),'floor',0,'Studio')
softbox('Ceiling silk',(-1.2,-.2,5.7),(0,.8,0),(5.1,3.2),525,(1,.935,.87),0)
softbox('Tall camera left',(-3.6,-3,2.25),(0,.5,1),(1.7,4.15),250,(.96,.966,1),0)
softbox('Short key',(3,-1.2,3.5),(0,.9,1.1),(2.65,2.35),372,(1,.922,.835),0)
softbox('North strip',(3.65,3.9,2.45),(0,1.4,.95),(.46,3.9),380,(.86,.911,1),0)
softbox('North sliver',(3.28,4.2,2.45),(0,1.4,.95),(.105,3.9),115,(.86,.911,1),0)
softbox('Backlight',(-1.3,4,4.6),(0,1,.5),(3.5,2.6),490,(.913,.948,1),0)
softbox('Key light',(-1,-1,2.5),(0,0,.77),(1.9,.48),35, spec=0)
floor.visible_glossy=False
materials['satin'].node_tree.nodes.get('Principled BSDF').inputs['Specular IOR Level'].default_value=.18
softbox('Vertical strip',(-3.6,-1,1.6),(0,.55,1),(.53,2.3),58,(1,.996,.983),0)
softbox('Leading edge',(3.0,1.77,1.0),(0,.85,1),(.07,2.4),9,(.88,.958,1),0)
exec((src/'lighting.py').read_text())
def camera(name,yaw,elev,d,target,span):
    a=radians(yaw);b=radians(elev);ctr=V(target)
    data=bpy.data.cameras.new(name);cam=link(name,data,'Cameras')
    cam.location=ctr+V((sin(a)*cos(b),-cos(a)*cos(b),sin(b)))*d
    data.lens=36*d/span;data.sensor_width=36;data.clip_start=.006;data.clip_end=180
    point(cam,ctr);return cam
cams={
 'hero':camera('Concert',52,14,8.1,(-.08,1.12,.751),3.9),
 'player':camera('Player',0,7,7.1,(0,.65,.94),3.38),
 'high':camera('Gallery',40,31,7.15,(-.06,1.09,.75),4.16),
 'side':camera('Profile',89,8,9.2,(0,1.30,.9),3.76),
 'back':camera('Spine',-128,18,8.4,(-.18,1.34,.89),3.98),
 'harp':camera('Scale',0,89.99,7.5,(0,1.35,.8),3.15),
 'detail':camera('Keyboard',-36,23,2.77,(-.055,.18,.88),1.86),
 'lyre':camera('Trapwork',26,7,3.1,(.06,.355,.33),1.76),
}
if (src/'fittings.py').exists():exec((src/'fittings.py').read_text())

if make!='yamaha':exec((src/'reshape.py').read_text())
if os.getenv('RECITAL'):
    exec((src/'recital.py').read_text())
if os.getenv('CONCERT'):
    exec((src/'concert.py').read_text())
if os.getenv('FOUNDRY'):
    assert not os.getenv('SAVE_STUDIO')
    exec((src/'foundry.py').read_text())
    foundry()
for o in S.objects:
    if o.hide_render:o.hide_viewport=True
exec((src/'views.py').read_text())
def render(n):
    pose(n)
    if n in appviews:marks(n)
    S.render.filepath=str(dest/(os.environ.get('TAG','')+n+'.png'))
    print('Render',S.render.filepath,flush=True)
    bpy.ops.render.render(write_still=True)
if os.getenv('LIVE'):
    exec((src/'live.py').read_text())
elif os.getenv('MOTION'):
    exec((src/'motion.py').read_text())
else:
    for n in names:render(n)
if os.getenv('SAVE_STUDIO'):
    pose('hero')
    S.render.filepath='//Concert.png'
    S.render.resolution_x=2400;S.render.resolution_y=1600
    S.cycles.samples=64
    S.render.use_persistent_data=False
    # Keep the opening view uncluttered and the cameras available in the outliner.
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.overlay.show_overlays=False
            space.show_gizmo=False
            space.shading.type='SOLID'
            space.shading.color_type='MATERIAL'
            space.shading.light='STUDIO'
            space.shading.show_cavity=True
            space.region_3d.view_distance=4
            space.region_3d.view_location=(0,1.14,.80)
            space.region_3d.view_rotation=S.camera.rotation_euler.to_quaternion()
            space.region_3d.view_perspective='CAMERA'
            space.region_3d.view_camera_zoom=9
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(dest/'Concert-Grand.blend'),compress=True)
