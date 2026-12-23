"""A self-contained, rotatable USDZ of the open pose. Run in the saved studio."""
from pathlib import Path
import bpy,zipfile,os
from mathutils import Vector
study=os.getenv('PLATE_STUDY')=='1'
bare=os.getenv('PLATE_STUDY')=='2'
if bare:
    exec(Path('art/cfx/foundry.py').read_text())
    iron=bpy.data.materials.new('Bare iron')
    iron.diffuse_color=(.225,.233,.245,1)
    iron.metallic=.52
    iron.roughness=.36
out=Path.cwd()/'dist/cfx2'/('Bare-Casting.usdz' if bare else 'Plate-Study.usdz' if study else 'Concert-Grand.usdz')
omit={'Reflection cards','Studio','Cameras'}
if study:omit.update({'Lid','Lid trim','Music_desk','Stay'})
for o in list(bpy.context.scene.objects):
    if (o.type!='MESH' or o.hide_render or o.hide_viewport or
        any(c.name in omit for c in o.users_collection) or (bare and not casting_part(o))):
        bpy.data.objects.remove(o,do_unlink=True)
    elif bare:
        for slot in o.material_slots:slot.material=iron
# Quick Look uses its own environment lighting. Retain a portable PBR surface.
for m in bpy.data.materials:
    if not m.node_tree:continue
    bs=m.node_tree.nodes.get('Principled BSDF')
    if not bs:continue
    for port in ['Base Color','Normal']:
        for e in list(bs.inputs[port].links):m.node_tree.links.remove(e)
    colors={'spruce':(.54,.285,.117),'wood':(.089,.016,.004),'ink':(.004,.0045,.0055)}
    if m.name in colors:bs.inputs['Base Color'].default_value=(*colors[m.name],1)
    if m.name=='ink':bs.inputs['Roughness'].default_value=.095
    for node in list(m.node_tree.nodes):
        if node.type not in {'BSDF_PRINCIPLED','OUTPUT_MATERIAL'}:m.node_tree.nodes.remove(node)
for o in bpy.context.scene.objects:
    o.location.y-=1.375
bpy.context.view_layer.update()
count=len(bpy.context.scene.objects)
assert count>(8 if bare else 250)
params=dict(filepath=str(out),check_existing=False,export_cameras=False,export_lights=False,
            export_custom_properties=False,convert_world_material=False,allow_unicode=False,
            export_uvmaps=False,export_mesh_colors=False,convert_orientation=True,
            export_global_up_selection='Y',export_global_forward_selection='NEGATIVE_Z',
            root_prim_path='/ConcertGrand',generate_preview_surface=True,triangulate_meshes=True)
assert bpy.ops.wm.usd_export(**params)=={'FINISHED'}
with zipfile.ZipFile(out) as bundle:
    assert bundle.testzip() is None
    assert all(p.compress_type==zipfile.ZIP_STORED for p in bundle.infolist())
    print('Packaged',bundle.namelist()[:5],flush=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
assert bpy.ops.wm.usd_import(filepath=str(out))=={'FINISHED'}
meshes=[o for o in bpy.context.scene.objects if o.type=='MESH']
coords=[o.matrix_world@Vector(corner) for o in meshes for corner in o.bound_box]
size=[max(c[i] for c in coords)-min(c[i] for c in coords) for i in range(3)]
print('Round trip',count,len(meshes),size,'materials',len(bpy.data.materials),flush=True)
assert len(meshes)==count
if bare:
    assert 1.4<size[0]<1.56 and 2.35<size[1]<2.56 and .13<size[2]<.17
    assert all(o.data.materials for o in meshes)
else:
    assert 1.59<size[0]<1.66 and 2.749<size[1]<2.76
    assert (1.0<size[2]<1.05) if study else (1.85<size[2]<1.93)
    assert len(bpy.data.materials)>=14
