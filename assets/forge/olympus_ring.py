import bpy, math, random
random.seed(3)
bpy.ops.wm.read_factory_settings(use_empty=True)
S=bpy.context.scene
def mat(name,c1,c2,rough,metal=1.0,bump=.35,glow=0):
    m=bpy.data.materials.new(name); m.use_nodes=True; n=m.node_tree.nodes; L=m.node_tree.links
    p=n['Principled BSDF']; co=n.new('ShaderNodeTexCoord')
    def noise(sc):
        t=n.new('ShaderNodeTexNoise'); t.inputs['Scale'].default_value=sc; t.inputs['Detail'].default_value=12
        L.new(co.outputs['Object'],t.inputs['Vector']); return t.outputs['Fac']
    r=n.new('ShaderNodeValToRGB'); e=r.color_ramp.elements
    e[0].position=.42; e[0].color=(*c1,1); e[1].position=.62; e[1].color=(*c2,1)
    L.new(noise(2.2),r.inputs['Fac']); L.new(r.outputs['Color'],p.inputs['Base Color'])
    p.inputs['Metallic'].default_value=metal; p.inputs['Roughness'].default_value=rough
    b=n.new('ShaderNodeBump'); b.inputs['Strength'].default_value=bump; b.inputs['Distance'].default_value=.12
    L.new(noise(14),b.inputs['Height']); L.new(b.outputs['Normal'],p.inputs['Normal'])
    if glow:
        p.inputs['Emission Color'].default_value=(*c2,1); p.inputs['Emission Strength'].default_value=glow
    return m
bronze=mat('bronze',(.09,.025,.008),(.62,.32,.08),.34)
dark=mat('dark',(.015,.006,.003),(.12,.045,.012),.55,bump=.7)
gold=mat('gold',(.35,.15,.03),(.95,.62,.18),.28)
red=mat('red',(.12,0,0),(.8,.02,.005),.08,metal=.2,bump=.05,glow=.5)
def put(o,m):
    o.data.materials.append(m)
    for f in o.data.polygons: f.use_smooth=True
    return o
def torus(R,r,z,m,x=0,y=0,rot=(0,0,0)):
    bpy.ops.mesh.primitive_torus_add(major_radius=R,minor_radius=r,location=(x,y,z),rotation=rot,major_segments=96,minor_segments=24)
    return put(bpy.context.object,m)
def disc(R,d,z,m):
    bpy.ops.mesh.primitive_cylinder_add(vertices=96,radius=R,depth=d,location=(0,0,z))
    o=put(bpy.context.object,m); b=o.modifiers.new('b','BEVEL'); b.width=.08; b.segments=3; b.limit_method='ANGLE'; return o
def ball(R,x,y,z,m,sz=1):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=R,location=(x,y,z),segments=48,ring_count=24)
    o=put(bpy.context.object,m); o.scale.z=sz; return o
for k in range(9): torus(.98+k*.115,.085,0,dark)
torus(1.92,.2,.22,bronze); torus(1.62,.07,.24,gold); torus(1.1,.14,.3,bronze); torus(.86,.06,.34,gold)
for i in range(16):
    a=i*math.tau/16; ball(.11,1.92*math.cos(a),1.92*math.sin(a),.4,gold)
for i in range(24):  # original sun-ray emblem
    a=i*math.tau/24; long=i%2==0
    bpy.ops.mesh.primitive_cone_add(vertices=4,radius1=.12,depth=.5 if long else .32,location=(1.36*math.cos(a),1.36*math.sin(a),.27),rotation=(0,math.pi/2,a))
    o=put(bpy.context.object,gold if long else bronze); o.data.polygons.foreach_set('use_smooth',[False]*len(o.data.polygons))
def light(x,y,z,e,c,s):
    l=bpy.data.lights.new('l','AREA'); l.energy=e; l.color=c; l.size=s
    o=bpy.data.objects.new('l',l); S.collection.objects.link(o); o.location=(x,y,z)
    o.rotation_euler=(-o.location).to_track_quat('-Z','Y').to_euler()
light(-5,3,4,600,(1,.45,.12),2); light(4,4,6,320,(1,.85,.65),3); light(3,-5,2,160,(1,.15,.03),2)
cam=bpy.data.cameras.new('c'); cam.type='ORTHO'; cam.ortho_scale=4.3
o=bpy.data.objects.new('c',cam); S.collection.objects.link(o); o.location=(0,0,15); S.camera=o
w=bpy.data.worlds.new('w'); S.world=w; w.use_nodes=True
bg=w.node_tree.nodes['Background']; bg.inputs['Color'].default_value=(.12,.05,.025,1)
S.render.engine='CYCLES'; S.cycles.samples=48; S.render.film_transparent=True; S.cycles.use_denoising=True
S.render.resolution_x=S.render.resolution_y=384
S.render.filepath='assets/forged/olympus-ring.png'
bpy.ops.render.render(write_still=True)
