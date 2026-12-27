"""Models every item of the bag and renders its picture. Run from the project root:

    blender -b --factory-startup -P assets/items/items.py -- OUTPUT_FOLDER [name ...]

Then `python assets/items/pack.py OUTPUT_FOLDER` puts the pictures on one sheet.
x is right, z is up and the camera looks along +y, a little from above.
"""
import math
import os
import random
import sys

import bpy
from mathutils import Euler, Matrix, Vector

OUT, *ONLY = sys.argv[sys.argv.index("--") + 1:]
SIZE = 256
pi, sin, cos = math.pi, math.sin, math.cos
MATS = {}


# Materials ------------------------------------------------------------------

def mat(name, colour, rough=.5, metal=0, bump=.15, grain=6, glow=0, worn=.35, stretch=(1, 1, 1)):
    if name in MATS:
        return MATS[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    n, link = nt.nodes, nt.links.new
    p = next(x for x in n if x.type == "BSDF_PRINCIPLED")
    rgb = [((int(colour[i:i + 2], 16) / 255) ** 2.2) for i in (0, 2, 4)]
    p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = metal
    at = n.new("ShaderNodeTexCoord")
    fit = n.new("ShaderNodeMapping")
    fit.inputs["Scale"].default_value = stretch
    noise = n.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = grain
    noise.inputs["Detail"].default_value = 6
    link(at.outputs["Object"], fit.inputs["Vector"])
    link(fit.outputs["Vector"], noise.inputs["Vector"])
    ramp = n.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = .3, .7
    ramp.color_ramp.elements[0].color = [c * .6 for c in rgb] + [1]
    ramp.color_ramp.elements[1].color = [min(1, c * 1.25) for c in rgb] + [1]
    link(noise.outputs["Fac"], ramp.inputs["Fac"])
    # Edges are rubbed bright.
    geo = n.new("ShaderNodeNewGeometry")
    edge = n.new("ShaderNodeValToRGB")
    edge.color_ramp.elements[0].position, edge.color_ramp.elements[1].position = .51, .6
    link(geo.outputs["Pointiness"], edge.inputs["Fac"])
    mix = n.new("ShaderNodeMixRGB")
    mix.blend_type = "SCREEN"
    much = n.new("ShaderNodeMath")
    much.operation = "MULTIPLY"
    much.inputs[1].default_value = worn
    link(edge.outputs["Color"], much.inputs[0])
    link(much.outputs[0], mix.inputs[0])
    link(ramp.outputs["Color"], mix.inputs[1])
    mix.inputs[2].default_value = [min(1, c * 1.8 + .08) for c in rgb] + [1]
    link(mix.outputs[0], p.inputs["Base Color"])
    b = n.new("ShaderNodeBump")
    b.inputs["Strength"].default_value = bump
    b.inputs["Distance"].default_value = .05
    link(noise.outputs["Fac"], b.inputs["Height"])
    link(b.outputs["Normal"], p.inputs["Normal"])
    if glow:
        p.inputs["Emission Color"].default_value = rgb + [1]
        p.inputs["Emission Strength"].default_value = glow
    MATS[name] = m
    return m


steel = lambda: mat("steel", "c3ccd6", .24, 1, .04, 5)
iron = lambda: mat("iron", "7d8794", .38, 1, .12, 8)
dark = lambda: mat("dark", "454b57", .45, 1, .15, 8)
brass = lambda: mat("brass", "e0a63e", .27, 1, .06, 6)
gold = lambda: mat("gold", "ffc23d", .2, 1, .04, 5)
silver = lambda: mat("silver", "e3e8ee", .18, 1, .04, 5)
wood = lambda: mat("wood", "8a5229", .55, 0, .3, 5, stretch=(6, 6, .7))
pale = lambda: mat("pale", "c08a4e", .55, 0, .25, 5, stretch=(6, 6, .7))
leather = lambda: mat("leather", "8c4a22", .5, 0, .3, 9)
hide = lambda: mat("hide", "4d2c1b", .55, 0, .3, 9)
tan = lambda: mat("tan", "b97f45", .55, 0, .3, 9)
slate = lambda: mat("slate", "3f5470", .6, 0, .3, 9)
linen = lambda: mat("linen", "d3bd8f", .85, 0, .35, 14)
paper = lambda: mat("paper", "ecd9a8", .8, 0, .12, 4)
pages = lambda: mat("pages", "f1e6c8", .85, 0, .5, 7, stretch=(.4, .4, 14))
red = lambda: mat("red", "b52a30", .5, 0, .2, 9)
blue = lambda: mat("blue", "24608f", .6, 0, .2, 9)
green = lambda: mat("green", "3e7f3a", .5, 0, .25, 8)
violet = lambda: mat("violet", "5b3696", .45, 0, .25, 9)
rope_ = lambda: mat("rope", "c79f60", .8, 0, .5, 16)
bone_ = lambda: mat("bone", "eadfc2", .55, 0, .2, 6)
wax = lambda: mat("wax", "f3ead2", .4, 0, .08, 4)
stone = lambda: mat("stone", "4f9a86", .28, 0, .15, 5)
ruby = lambda: mat("ruby", "e0203a", .07, 0, 0, 2, .35, 0)
aqua = lambda: mat("aqua", "26b7dd", .07, 0, 0, 2, .45, 0)
fire = lambda: mat("fire", "ff7a14", .5, 0, 0, 3, .9, 0)
core = lambda: mat("core", "ffd052", .5, 0, 0, 3, 1.1, 0)
black = lambda: mat("black", "15121a", .7, 0, 0)


# Shapes ---------------------------------------------------------------------

def done(o, m, smooth=True, bevel=0, sub=0, angle=40):
    o.data.materials.append(m)
    if bevel:
        b = o.modifiers.new("b", "BEVEL")
        b.width, b.segments, b.limit_method = bevel, 3, "ANGLE"
    if sub:
        s = o.modifiers.new("s", "SUBSURF")
        s.levels = s.render_levels = sub
    if smooth and o.type == "MESH":
        for f in o.data.polygons:
            f.use_smooth = True
        if not sub:
            o.data.set_sharp_from_angle(angle=math.radians(angle))
    return o


def mesh(verts, faces, m, **k):
    me = bpy.data.meshes.new("m")
    me.from_pydata([tuple(v) for v in verts], [], faces)
    me.validate()
    import bmesh
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    o = bpy.data.objects.new("m", me)
    bpy.context.collection.objects.link(o)
    return done(o, m, **k)


def put(o, at=(0, 0, 0), turn=(0, 0, 0), size=(1, 1, 1)):
    o.location, o.scale = at, size
    o.rotation_euler = [math.radians(a) for a in turn]
    return o


def box(size, at, m, bevel=.03, turn=(0, 0, 0), sub=0):
    x, y, z = (s / 2 for s in size)
    v = [(a, b, c) for a in (-x, x) for b in (-y, y) for c in (-z, z)]
    f = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    return put(mesh(v, f, m, bevel=bevel, sub=sub), at, turn)


def lathe(profile, m, at=(0, 0, 0), turn=(0, 0, 0), n=40, size=(1, 1, 1), wave=0, waves=9, **k):
    v, f = [], []
    for r, z in profile:
        for i in range(n):
            a = 2 * pi * i / n
            q = r * (1 + wave * sin(a * waves))
            v.append((q * cos(a), q * sin(a), z))
    for j in range(len(profile) - 1):
        for i in range(n):
            k2 = (i + 1) % n
            f.append((j * n + i, j * n + k2, (j + 1) * n + k2, (j + 1) * n + i))
    f += [tuple(range(n)), tuple(range((len(profile) - 1) * n, len(profile) * n))]
    return put(mesh(v, f, m, **k), at, turn, size)


def rod(r, a, b, m, r2=None, bevel=.01):
    """A round bar from a to b."""
    a, b = Vector(a), Vector(b)
    o = lathe([(r, 0), (r if r2 is None else r2, (b - a).length)], m, bevel=bevel, n=28)
    o.location = a
    o.rotation_euler = (b - a).to_track_quat("Z", "Y").to_euler()
    return o


def ball(r, at, m, size=(1, 1, 1), turn=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=40, ring_count=24, radius=r)
    return put(done(bpy.context.object, m), at, turn, size)


def ring(R, r, at, m, turn=(90, 0, 0), size=(1, 1, 1)):
    bpy.ops.mesh.primitive_torus_add(major_radius=R, minor_radius=r, major_segments=56, minor_segments=14)
    return put(done(bpy.context.object, m), at, turn, size)


def plate(points, thick, m, at=(0, 0, 0), bevel=.03, turn=(0, 0, 0)):
    """A flat shape of points (x, z)."""
    n = len(points)
    v = [(x, -thick / 2, z) for x, z in points] + [(x, thick / 2, z) for x, z in points]
    f = [tuple(range(n)), tuple(range(n, 2 * n))] + [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)]
    return put(mesh(v, f, m, bevel=bevel), at, turn)


def tube(points, r, m, loop=False, radii=None):
    c = bpy.data.curves.new("c", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", r, 6, True
    s = c.splines.new("NURBS")
    s.points.add(len(points) - 1)
    for i, p in enumerate(points):
        s.points[i].co = (*p, 1)
        s.points[i].radius = radii[i] if radii else 1
    s.order_u, s.use_endpoint_u, s.use_cyclic_u, s.resolution_u = 3, True, loop, 8
    o = bpy.data.objects.new("c", c)
    bpy.context.collection.objects.link(o)
    c.materials.append(m)
    return o


def surf(fn, nu, nv, m, thick=.05, loop=False, sub=1):
    """fn(u, v) with both from 0 to 1 gives a point."""
    v = [fn(i / (nu if loop else nu - 1), j / (nv - 1)) for j in range(nv) for i in range(nu)]
    f = [(j * nu + i, j * nu + (i + 1) % nu, (j + 1) * nu + (i + 1) % nu, (j + 1) * nu + i)
         for j in range(nv - 1) for i in range(nu if loop else nu - 1)]
    o = mesh(v, f, m)
    s = o.modifiers.new("t", "SOLIDIFY")
    s.thickness, s.offset = thick, 0
    e = o.modifiers.new("s", "SUBSURF")
    e.levels = e.render_levels = sub
    return o


def smooth(points, t):
    """The value at t of points (t, value), eased."""
    for (a, x), (b, y) in zip(points, points[1:]):
        if t <= b:
            k = (t - a) / (b - a)
            k = k * k * (3 - 2 * k)
            return x + (y - x) * k
    return points[-1][1]


def turned(degrees, *_):
    """Turns everything made so far in the picture plane."""
    m = Matrix.Rotation(math.radians(degrees), 4, "Y")
    bpy.context.view_layer.update()
    for o in things():
        o.matrix_world = m @ o.matrix_world


def things():
    return [o for o in bpy.context.scene.objects if o.type in ("MESH", "CURVE")]


# Parts that several items share ---------------------------------------------

def blade(length, w, thick, m, at=0, tip=.3, waist=0):
    rows = []
    n = 14
    for i in range(n + 1):
        t = i / n
        q = w * (1 - waist * sin(pi * min(1, t * 1.3)))
        if t > 1 - tip:
            q *= max(.02, 1 - ((t - 1 + tip) / tip) ** 1.7)
        z = at + t * length
        k = thick * (.35 + .65 * q / w)
        rows.append([(-q, 0, z), (-q * .3, -k, z), (q * .3, -k, z), (q, 0, z), (q * .3, k, z), (-q * .3, k, z)])
    v = [p for r in rows for p in r]
    f = [(j * 6 + i, j * 6 + (i + 1) % 6, (j + 1) * 6 + (i + 1) % 6, (j + 1) * 6 + i) for j in range(n) for i in range(6)]
    f += [tuple(range(6)), tuple(range(n * 6, n * 6 + 6))]
    return mesh(v, f, m, angle=12)


def grip(a, b, r, m, wire):
    rod(r, (0, 0, a), (0, 0, b), m)
    n = int((b - a) / (r * .9))
    for i in range(1, n):
        ring(r * 1.02, r * .16, (0, 0, a + (b - a) * i / n), wire, (0, 12, 0))


def sword(length, w, guard, handle, m=None, trim=None, wrap=None):
    m, trim, wrap = m or steel(), trim or brass(), wrap or hide()
    blade(length, w, w * .42, m)
    plate([(-w * .16, .1), (w * .16, .1), (w * .16, length * .68), (0, length * .72), (-w * .16, length * .68)], w * .92, dark(), bevel=.005)
    tube([(-guard, 0, .06), (-guard * .5, 0, -.02), (0, 0, -.02), (guard * .5, 0, -.02), (guard, 0, .06)], w * .42, trim, radii=[1.1, .8, 1.3, .8, 1.1])
    for x in (-guard, guard):
        ball(w * .55, (x, 0, .06), trim)
    grip(-handle, -.03, w * .4, wrap, trim)
    ball(w * .72, (0, 0, -handle - w * .35), trim, (1, .7, 1))
    ball(w * .3, (0, -w * .45, -handle - w * .35), ruby(), (1, .5, 1))


def torso(low, m, flare=.62, folds=0, neck=.27, thick=.06):
    prof = [(0, flare), (.35, .54), (.68, .66), (.86, .6), (1, neck)]
    high = [(0, low), (.86, .72), (1, .84)]

    def at(u, v):
        a = 2 * pi * u
        w = smooth(prof, v) * (1 + folds * (1 - v) * sin(a * 11))
        return (w * cos(a), w * .52 * sin(a) * (1 if v < .8 else 1 - (v - .8) * .4), low + (high[1][1] - low) * v / .86 if v < .86 else smooth(high, v))
    surf(at, 64, 26, m, thick, True)
    return at


def sleeve(side, m, length=.42, r0=.25, r1=.23, drop=.42, thick=.05, folds=0):
    a, b = Vector((side * .44, 0, .6)), Vector((side * (.44 + length), 0, .6 - drop))
    d = (b - a).normalized()
    s = Vector((0, 1, 0))
    t = d.cross(s)

    def at(u, v):
        w = r0 + (r1 - r0) * v
        q = 2 * pi * u
        w *= 1 + folds * v * sin(q * 6)
        return tuple(a + (b - a) * v + s * (w * .85 * cos(q)) + t * (w * sin(q)))
    surf(at, 32, 8, m, thick, True)
    return at


def mail(at, m, nu, nv, r, span=(.5, 1), low=0):
    """Rows of rings laid over the front of a surface."""
    V, F = [], []
    N, K = 12, 5
    for j in range(nv):
        for i in range(nu):
            u = span[0] + (span[1] - span[0]) * (i + (j % 2) * .5) / nu
            v = low + (.985 - low) * j / (nv - 1)
            p = Vector(at(u, v))
            e = .004
            du, dv = Vector(at(u + e, v)) - p, Vector(at(u, min(1, v + e))) - Vector(at(u, min(1, v + e) - e))
            x = du.normalized()
            n = du.cross(dv).normalized()
            y = n.cross(x)
            tilt = (n * .45 + y).normalized()
            base = len(V)
            up = x.cross(tilt)
            for a in range(N):
                q = 2 * pi * a / N
                out = x * cos(q) + tilt * sin(q)
                for b in range(K):
                    k = 2 * pi * b / K
                    V.append(p + n * .035 + out * (r + r * .27 * cos(k)) + up * (r * .27 * sin(k)))
            for a in range(N):
                for b in range(K):
                    F.append((base + a * K + b, base + ((a + 1) % N) * K + b, base + ((a + 1) % N) * K + (b + 1) % K, base + a * K + (b + 1) % K))
    return mesh(V, F, m)


def buckle(at, s, m=None):
    m = m or brass()
    x, y, z = at
    for dx, dz, w, h in ((-1, 0, .22, 1), (1, 0, .22, 1), (0, .85, 1.1, .22), (0, -.85, 1.1, .22)):
        box((s * w * 2, s * .5, s * h * 2), (x + dx * s, y, z + dz * s), m, s * .15)
    rod(s * .13, (x - s * .9, y - s * .2, z), (x + s * .9, y - s * .3, z), m)


def belt(z, rx, ry, h, m):
    return surf(lambda u, v: (rx * cos(2 * pi * u), ry * sin(2 * pi * u), z + h * (v - .5)), 48, 4, m, .05, True)


def sack(m, flap, strap):
    """A backpack without its extras."""
    box((1.3, .7, 1.25), (0, 0, -.25), m, .1, sub=2).scale = (1.12, 1.1, 1.08)
    box((1.2, .6, .5), (0, .02, .36), m, .1, sub=2)
    surf(lambda u, v: ((u - .5) * (1.24 - .1 * v), -.12 - .36 * sin(v * pi / 2) - .02 * cos((u - .5) * 6), .58 - .62 * v ** 1.6 + .02 * sin(u * 9)), 14, 12, flap, .07)
    box((.86, .2, .46), (0, -.42, -.52), flap, .06)
    box((.88, .06, .2), (0, -.52, -.36), m, .03)
    for x in (-.34, .34):
        box((.13, .05, .62), (x, -.51, -.02), strap, .015)
        buckle((x, -.55, -.12), .085)
    for x in (-.7, .7):
        box((.16, .4, .5), (x, -.02, -.5), flap, .06)
    ring(.16, .035, (0, .02, .66), strap)


def chain(points, r, m):
    P = [Vector(p) for p in points]
    for i, (a, b) in enumerate(zip(P, P[1:])):
        o = ring(r, r * .3, (a + b) / 2, m, (0, 0, 0), (1, 1, 1))
        d = (b - a).normalized()
        side = Vector((0, 1, 0)) if i % 2 else d.cross(Vector((0, 1, 0)))
        o.rotation_euler = Matrix((d, d.cross(side) * -1, side)).transposed().to_euler()
        o.scale = (1.3, .85, 1)


def arc(cx, cz, rx, rz, a, b, n, y=0):
    return [(cx + rx * cos(a + (b - a) * i / (n - 1)), y, cz + rz * sin(a + (b - a) * i / (n - 1))) for i in range(n)]


def jewel(r, at, m, turn=(90, 0, 0), deep=.6):
    n = 8
    v = [(r * .55 * cos(2 * pi * i / n), r * .55 * sin(2 * pi * i / n), r * .32) for i in range(n)]
    v += [(r * cos(2 * pi * (i + .5) / n), r * sin(2 * pi * (i + .5) / n), 0) for i in range(n)] + [(0, 0, -r * deep)]
    f = [tuple(range(n))]
    for i in range(n):
        k = (i + 1) % n
        f += [(i, n + i, k), (k, n + i, n + k), (n + i, 2 * n, n + k)]
    o = mesh(v, f, m, smooth=False)
    return put(o, at, turn)


def coin(at, turn=(0, 0, 0), r=.34, m=None):
    m = m or gold()
    e = Euler([math.radians(a) for a in turn])
    lathe([(r * .93, -.045), (r, -.03), (r, .03), (r * .93, .045), (r * .82, .045), (r * .79, .02), (0.001, .02)], m, at, turn)
    lathe([(r * .36, .01), (r * .3, .05), (.001, .06)], m, Vector(at) + e.to_matrix() @ Vector((0, 0, .01)), turn, n=4)


def book(cover, trim, gem):
    box((1.3, .12, 1.7), (0, -.2, 0), cover, .04)
    box((1.3, .12, 1.7), (0, .2, 0), cover, .04)
    box((1.2, .3, 1.58), (.02, 0, 0), pages(), .01)
    lathe([(.26, -.85), (.26, .85)], cover, (-.62, 0, 0), size=(.55, 1, 1), bevel=.03)
    for z in (-.55, 0, .55):
        ring(.27, .035, (-.62, 0, z), trim, (0, 0, 0), (.6, 1, 1))
    for x, z in ((-.42, .67), (.52, .67), (-.42, -.67), (.52, -.67)):
        sx, sz = (1 if x > 0 else -1), (1 if z > 0 else -1)
        plate([(x + sx * .13, z + sz * .19), (x - sx * .26, z + sz * .19), (x + sx * .13, z - sz * .24)], .08, trim, (0, -.26, 0), .02)
    if gem:
        ring(.36, .045, (.05, -.27, 0), trim)
        for i in range(4):
            a = i * pi / 2 + pi / 4
            rod(.03, (.05 + .2 * cos(a), -.27, .2 * sin(a)), (.05 + .55 * cos(a), -.27, .55 * sin(a)), trim)
        jewel(.25, (.05, -.28, 0), gem)
    box((.3, .1, .2), (.62, -.24, 0), trim, .03)
    box((.09, .5, .2), (.69, 0, 0), trim, .03)


def parchment(w, h, curl=.12):
    return surf(lambda u, v: ((u - .5) * w * (1 + .015 * sin(v * 23)), -curl * cos((v - .5) * 5) + .05 * sin(u * 5), (v - .5) * h * (1 + .015 * sin(u * 19))), 22, 22, paper(), .03)


def torch_flame(at, s):
    x, y, z = at
    prof = [(.05, 0), (.3, .18), (.36, .4), (.26, .72), (.12, 1.02), (.01, 1.3)]
    for m, k, dy in ((fire(), 1, 0), (core(), .58, -.18)):
        o = lathe([(r * s * k, h * s * k) for r, h in prof], m, (x, y + dy * s, z), sub=1, wave=.12, waves=5)
        for v in o.data.vertices:
            v.co.x += .1 * s * sin(v.co.z / s * 4)


# The items ------------------------------------------------------------------

def chain_mail():
    at = torso(-.95, dark())
    mail(at, steel(), 21, 27, .055)
    for s in (-1, 1):
        q = sleeve(s, dark())
        mail(q, steel(), 13, 8, .052, (0, 1))
        e = [q(i / 24, 1) for i in range(24)]
        tube(e, .04, brass(), True)
    tube([at(i / 40, 0) for i in range(40)], .035, brass(), True)
    tube([at(i / 30, 1) for i in range(30)], .05, leather(), True)
    belt(-.32, .63, .39, .2, leather())
    buckle((0, -.44, -.32), .14)


def chain_shirt():
    at = torso(-.5, dark(), .6)
    mail(at, silver(), 17, 18, .068)
    for s in (-1, 1):
        q = sleeve(s, dark(), .3, .25, .24, .3)
        mail(q, silver(), 11, 5, .062, (0, 1))
    tube([at(i / 30, 1) for i in range(30)], .06, tan(), True)
    for z in (.5, .3, .1):
        box((.34, .06, .07), (0, -.4, z), leather(), .02)
        ball(.045, (-.13, -.44, z), brass()), ball(.045, (.13, -.44, z), brass())


def leather_armor():
    torso(-.35, leather(), .56)
    for i in range(7):
        a = pi + pi * (i + .5) / 7
        x, y = .58 * cos(a), .36 * sin(a)
        box((.24, .07, .62), (x, y, -.68), leather() if i % 2 else tan(), .03, (0, 0, math.degrees(a) + 90))
        ball(.035, (x * 1.06, y * 1.1 - .03, -.88), brass())
    for s in (-1, 1):
        for k in range(3):
            surf(lambda u, v, k=k: (s * (.5 + .16 * k + (.2) * sin(v * pi / 2)), -.34 * cos(u * pi) * (1 - .08 * k), .72 - .13 * k - .24 * v ** 1.5 - .05 * abs(cos(u * pi))), 14, 7, tan() if k % 2 else leather(), .06)
        for z in (.35, .1, -.12):
            ball(.05, (s * .33, -.37, z), brass())
    tube([(.0, -.37, .7), (0, -.39, .3), (0, -.36, -.2)], .03, hide())
    for i in range(5):
        z = .52 - i * .15
        rod(.022, (-.1, -.4, z), (.1, -.4, z - .1), linen()), rod(.022, (.1, -.4, z), (-.1, -.4, z - .1), linen())
    belt(-.36, .6, .38, .18, hide())
    buckle((0, -.43, -.36), .13)


def robe(low=-1.35, flare=.86):
    at = torso(low, blue(), flare, .05)
    for s in (-1, 1):
        q = sleeve(s, blue(), .55, .24, .42, .75, folds=.04)
        tube([q(i / 24, 1) for i in range(24)], .045, gold(), True)
    for dx in (-.07, .07):
        tube([(dx, at(.75, v / 12)[1] - .045, at(.75, v / 12)[2]) for v in range(13)], .035, gold())
    tube([at(i / 40, 0) for i in range(40)], .05, gold(), True)
    tube([at(i / 30, 1) for i in range(30)], .075, gold(), True)
    belt(-.3, .57, .36, .13, violet())
    tube([(.1, -.4, -.3), (.16, -.45, -.6), (.14, -.5, -.95)], .035, gold()), ball(.07, (.14, -.5, -1), gold())
    jewel(.13, (0, -.42, .62), aqua())


def heater(k=1):
    pts = [(-.8 * k, .95 * k), (0, 1.02 * k), (.8 * k, .95 * k)]
    side = [(.82, .5), (.78, .1), (.66, -.3), (.45, -.68), (.2, -.98)]
    return pts + [(x * k, z * k) for x, z in side] + [(0, -1.15 * k)] + [(-x * k, z * k) for x, z in side[::-1]]


def domed(face, rim, boss, split=None):
    out = heater()
    n = len(out)

    def disc(m, lo=0, hi=n):
        v, f = [], []
        steps = 7
        for j in range(steps + 1):
            t = j / steps
            for x, z in out:
                v.append((x * t, -.3 * (1 - t * t), z * t))
        for j in range(steps):
            for i in range(lo, hi):
                k = (i + 1) % n
                f.append((j * n + i, j * n + k, (j + 1) * n + k, (j + 1) * n + i))
        o = mesh(v, f, m)
        o.modifiers.new("t", "SOLIDIFY").thickness = .06
    if split:
        disc(face, 1, 8), disc(split, 8, n), disc(split, 0, 1)
    else:
        disc(face)
    tube([(x, -.02, z) for x, z in out], .075, rim, True)
    tube([(0, -.05, .98), (0, -.35, .1), (0, -.05, -1.1)], .05, rim)
    ball(.25, (0, -.3, .1), boss, (1, .7, 1)), ring(.27, .045, (0, -.32, .1), rim)
    for x, z in ((-.55, .68), (.55, .68), (-.5, -.15), (.5, -.15)):
        ball(.055, (x, -.2, z), rim)


def shield(): domed(steel(), brass(), brass())
def thing_shield(): domed(red(), iron(), iron(), mat("cream", "e9dcc0", .5, 0, .2, 9))


def greatsword(): sword(2.5, .17, .52, .72, wrap=red()), turned(45)
def shortsword(): sword(1.45, .17, .36, .42), turned(45)


def dagger():
    sword(.85, .15, .26, .38, silver(), dark(), red()), turned(45)


def thing_blade():
    L = [(0, 0), (.02, .5), (.12, 1), (.3, 1.45), (.58, 1.85)]
    R = [(.44, 1.4), (.38, 1), (.32, .5), (.28, 0)]
    plate([(x - .14, z) for x, z in L + R], .1, steel(), bevel=.045)
    ring(.2, .045, (.1, 0, -.22), brass(), (90, 0, 0), (1, 1.3, 1)), box((.55, .22, .09), (0, 0, 0), brass(), .03)
    grip(-.5, -.04, .075, hide(), brass()), ball(.12, (0, 0, -.56), brass()), turned(38)


def flail():
    rod(.085, (0, 0, -1.3), (0, 0, .2), wood()), grip(-1.25, -.75, .1, hide(), brass())
    lathe([(.09, 0), (.13, .03), (.13, .16), (.06, .2)], iron(), (0, 0, .15)), ball(.12, (0, 0, -1.33), iron())
    turned(38)
    a = Vector((.35 * sin(math.radians(38)), 0, .35 * cos(math.radians(38))))
    chain([a, a + Vector((.13, 0, .12)), a + Vector((.3, 0, .16)), a + Vector((.46, 0, .08)), a + Vector((.55, 0, -.08))], .085, steel())
    c = a + Vector((.6, 0, -.52))
    ball(.36, c, iron())
    for i in range(18):
        z = 1 - 2 * (i + .5) / 18
        q = i * 2.39996
        d = Vector((math.sqrt(1 - z * z) * cos(q), math.sqrt(1 - z * z) * sin(q), z))
        rod(.085, c + d * .32, c + d * .56, steel(), .004, 0)


def javelin():
    for i, (x, q) in enumerate(((-.2, -7), (0, 0), (.2, 7))):
        old = things()
        y = -.12 * i
        rod(.05, (0, y, -1.5), (0, y, 1.05), wood())
        o = blade(.55, .13, .05, steel(), 1.02, .8)
        o.location.y = y
        rod(.065, (0, y, .92), (0, y, 1.06), brass())
        for z in (.7, .76, .82):
            ring(.055, .025, (0, y, z), red(), (0, 0, 0))
        for z in (-.12, -.02, .08):
            ring(.052, .03, (0, y, z), leather(), (0, 0, 0))
        m = Matrix.Translation((x, 0, 0)) @ Matrix.Rotation(math.radians(q), 4, "Y")
        bpy.context.view_layer.update()
        for o in things():
            if o not in old:
                o.matrix_world = m @ o.matrix_world
    turned(42)


def dungeoneers_pack():
    sack(leather(), tan(), hide())
    lathe([(.2, -.72), (.22, -.66), (.22, .66), (.2, .72)], green(), (0, .02, .85), (0, 90, 0), wave=.02)
    for x in (-.4, .4):
        ring(.23, .035, (x, .02, .85), hide(), (0, 90, 0))
    rod(.055, (.86, -.1, -.8), (.86, -.1, .35), wood()), lathe([(.07, 0), (.11, .1), (.09, .26)], linen(), (.86, -.1, .3)), torch_flame((.86, -.1, .5), .34)
    for i in range(4):
        ring(.22 - .012 * i, .038, (-.9 - .0 * i, -.12 - .05 * i, -.25), rope_(), (90, 0, 0), (.75, 1.2, 1))


def burglars_pack():
    sack(slate(), mat("night", "263347", .6, 0, .3, 9), hide())
    for i in range(4):
        ring(.36 - .02 * (i % 2), .055, (0, -.1 + .1 * i, .85), rope_(), (90, 0, 0), (1.35, .72, 1))
    tube([(-.92, -.2, -.9), (-.92, -.2, .2), (-.92, -.2, .75), (-.78, -.2, .95), (-.6, -.2, .85)], .05, iron())
    x, z = .92, -.35
    box((.32, .32, .07), (x, -.2, z - .27), dark(), .02), box((.32, .32, .07), (x, -.2, z + .25), dark(), .02)
    box((.2, .2, .42), (x, -.2, z), core(), .04)
    for a in (-.13, .13):
        rod(.02, (x + a, -.34, z - .25), (x + a, -.34, z + .25), dark())
    lathe([(.17, 0), (.05, .16)], dark(), (x, -.2, z + .28)), ring(.09, .02, (x, -.2, z + .5), dark())


def scholars_pack():
    for i, (x, h, q) in enumerate(((-.4, .55, -10), (0, .75, 3), (.36, .5, 12))):
        lathe([(.13, 0), (.13, h + .3)], paper(), (x, .05, .4), (0, q, 0))
        lathe([(.09, 0), (.09, .03), (.05, .03), (.05, .06)], tan(), (x + (h + .28) * sin(math.radians(q)), .05, .4 + (h + .28) * cos(math.radians(q))), (0, q, 0))
        ring(.14, .03, (x + .4 * sin(math.radians(q)), .05, .8), red() if i != 1 else blue(), (0, q, 0))
    sack(tan(), leather(), red())
    lathe([(.17, 0), (.2, .06), (.2, .22), (.08, .3), (.08, .38), (.1, .4)], blue(), (.92, -.2, -.85))
    tube([(.94, -.2, -.5), (1.02, -.2, 0), (1.2, -.2, .5)], .02, bone_())
    surf(lambda u, v: (1 + .22 * v + (u - .5) * .26 * sin(pi * min(1, v + .12)), -.22 + .05 * abs(u - .5), -.15 + .85 * v), 7, 12, wax(), .02)


def priests_pack():
    sack(linen(), mat("sand", "bfa677", .85, 0, .35, 14), leather())
    lathe([(.19, -.76), (.22, -.7), (.22, .7), (.19, .76)], red(), (0, .02, .85), (0, 90, 0), wave=.02)
    for x in (-.45, .45):
        ring(.23, .035, (x, .02, .85), gold(), (0, 90, 0))
    ball(.12, (0, -.56, -.56), gold(), (1, .4, 1))
    for i in range(8):
        a = i * pi / 4
        rod(.03, (.13 * cos(a), -.56, -.56 + .13 * sin(a)), (.21 * cos(a), -.56, -.56 + .21 * sin(a)), gold(), .008)
    for x, h in ((-.92, .8), (.88, .62), (1.06, .42)):
        rod(.085, (x, -.15, -.85), (x, -.15, -.85 + h), wax()), torch_flame((x, -.15, -.83 + h), .17)


def gold_():
    random.seed(4)
    for x, y, n in ((-.55, .1, 5), (.12, .25, 8), (.72, .1, 4), (-.2, -.35, 3), (.45, -.35, 5)):
        for i in range(n):
            coin((x + random.uniform(-.04, .04), y + random.uniform(-.04, .04), -.6 + i * .1), (0, 0, random.uniform(0, 90)))
    coin((-.72, -.62, -.38), (68, 0, 14)), coin((.92, -.55, -.52), (24, 18, 0)), coin((.1, -.72, -.6), (4, -6, 20))


def shortbow():
    pts = [(.62, 0, 1.25), (.5, 0, 1.15), (.12, 0, .92), (-.12, 0, .5), (-.05, 0, 0), (-.12, 0, -.5), (.12, 0, -.92), (.5, 0, -1.15), (.62, 0, -1.25)]
    tube(pts, .075, wood(), radii=[.5, .7, .95, 1.15, 1.2, 1.15, .95, .7, .5])
    rod(.012, (.55, 0, 1.2), (.55, 0, -1.2), linen())
    for i in range(7):
        ring(.085, .032, (-.065, 0, -.2 + i * .066), red() if i in (0, 6) else hide(), (0, 0, 0))
    for s in (1, -1):
        ball(.08, (.6, 0, 1.23 * s), brass()), ring(.09, .025, (-.11, 0, .52 * s), brass(), (0, 0, 0))
    turned(38)


def arrow(x, y, q, m, low=-.6):
    old = things()
    rod(.035, (0, 0, low), (0, 0, 1.2), pale())
    for a in (0, 120, 240):
        plate([(.03, .72), (.2, .82), (.2, 1.12), (.03, 1.18)], .02, m, bevel=.004, turn=(0, 0, a + 20))
    ball(.045, (0, 0, 1.21), hide())
    t = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(math.radians(q), 4, "Y")
    bpy.context.view_layer.update()
    for o in things():
        if o not in old:
            o.matrix_world = t @ o.matrix_world


def arrows():
    for x, y, q, m in ((-.2, .1, -7, wax()), (.2, .1, 7, wax()), (0, -.1, 0, red()), (-.1, .2, -2, red()), (.12, -.14, 11, wax())):
        arrow(x, y, q, m)
    lathe([(.26, -1.3), (.3, -1.2), (.4, .3), (.4, .42), (.34, .42), (.32, .3)], leather())
    for z, r in ((.36, .41), (-.35, .365), (-1.18, .315)):
        belt(z, r, r, .12, hide()), ball(.05, (0, -r - .02, z), brass())
    tube([(.38, -.1, .3), (.75, -.1, -.1), (.7, -.1, -.7), (.32, -.1, -1.05)], .045, hide())
    turned(14)


def quarterstaff():
    tube([(0, 0, -1.6), (.03, 0, -1), (-.03, 0, -.3), (.03, 0, .4), (0, 0, 1)], .075, wood(), radii=[.8, 1, .9, 1.1, 1.3])
    lathe([(.09, 0), (.1, .1), (.05, .14)], iron(), (0, 0, -1.65), (0, 0, 0))
    for q in range(4):
        a = q * pi / 2 + pi / 4
        c, s = cos(a), sin(a)
        tube([(0, 0, .85), (.2 * c, .2 * s, 1.05), (.3 * c, .3 * s, 1.3), (.16 * c, .16 * s, 1.6)], .06, wood(), radii=[1.2, 1, .8, .3])
    lathe([(.01, -.36), (.2, -.05), (.2, .1), (.01, .42)], aqua(), (0, 0, 1.32), n=6, angle=5)
    for z in (-.1, 0, .1, .2):
        ring(.08, .03, (0, 0, z), leather(), (0, 0, 0))
    ring(.11, .04, (0, 0, .86), brass(), (0, 0, 0)), turned(42)


def mace():
    rod(.075, (0, 0, -1.2), (0, 0, .7), dark()), grip(-1.15, -.55, .1, red(), brass()), ball(.14, (0, 0, -1.22), brass())
    lathe([(.1, 0), (.17, .05), (.1, .1)], brass(), (0, 0, -.52)), lathe([(.09, 0), (.19, .15), (.19, .7), (.08, .85)], iron(), (0, 0, .45))
    for i in range(7):
        plate([(.12, .5), (.42, .75), (.46, .92), (.42, 1.08), (.12, 1.28)], .075, steel(), bevel=.02, turn=(0, 0, i * 360 / 7 + 12))
    lathe([(.1, 0), (.12, .06), (.01, .28)], brass(), (0, 0, 1.28)), turned(42)


def thieves_tools():
    surf(lambda u, v: ((u - .5) * 2.1, -.04 * sin(u * 9) + .05, -.8 + 1.4 * v), 20, 8, leather(), .08)
    surf(lambda u, v: ((u - .5) * 2.12, -.14 - .03 * sin(u * 9), -.82 + .62 * v), 20, 5, tan(), .06)
    tube([(-1.03, -.18, -.2), (0, -.2, -.2), (1.03, -.18, -.2)], .03, hide())
    for i, x in enumerate((-.8, -.4, 0, .4, .8)):
        h = (.75, .6, .9, .68, .8)[i]
        rod(.05, (x, -.09, -.7), (x, -.09, h - .35), steel(), .035)
        t = h - .35
        if i in (0, 3):
            tube([(x, -.09, t - .05), (x, -.09, t + .12), (x + .17, -.09, t + .16)], .035, steel())
        elif i == 1:
            for k in range(3):
                box((.14, .05, .05), (x + .06, -.09, t - .02 - k * .11), steel(), .01)
        elif i == 2:
            ring(.13, .04, (x, -.09, t + .1), brass())
        else:
            box((.2, .05, .16), (x, -.09, t + .06), steel(), .02)
        for z in (-.7, -.32):
            ball(.03, (x + .2, -.19, z), brass())
    box((.16, .06, .7), (1.0, -.22, -.2), red(), .02), buckle((1.0, -.27, -.2), .1), turned(-6)


def sunburst(m):
    for i in range(16):
        a = 2 * pi * i / 16
        r = .92 if i % 2 == 0 else .7
        w = .11 if i % 2 == 0 else .08
        plate([(-w, .36), (w, .36), (0, r)], .09, m, bevel=.02, turn=(0, 360 * i / 16, 0))
    lathe([(.44, 0), (.46, .05), (.4, .12), (.34, .1), (.001, .13)], m, (0, .02, 0), (90, 0, 0))


def holy_symbol():
    sunburst(gold()), jewel(.2, (0, -.14, 0), mat("dawn", "fff3c4", .1, 0, 0, 2, .6, 0))
    ring(.09, .03, (0, 0, .98), gold(), (90, 0, 0))
    for s in (-1, 1):
        chain([(s * (.05 + .75 * math.sin(t * pi / 2 / 9)), .02, 1.05 + .75 * t / 9) for t in range(10)], .062, brass())


def spellbook(): book(violet(), gold(), aqua()), turned(-8)
def thing_book(): book(red(), brass(), None), turned(-8)


def pouch(m, tie, open_=False):
    prof = [(.05, -.8), (.45, -.78), (.75, -.5), (.78, -.15), (.6, .2), (.3, .42), (.24, .5), (.34, .66), (.46, .8)]
    lathe(prof[:-1] + [(.46, .8), (.38, .78), (.2, .55)], m, size=(1, .8, 1), wave=.05, waves=9, sub=1, n=54)
    for z in (.44, .5, .56):
        ring(.27, .045, (0, 0, z), tie, (0, 4, 0), (1, .85, 1))
    for s in (-1, 1):
        tube([(0, -.24, .5), (s * .2, -.42, .4), (s * .26, -.52, .1), (s * .2, -.6, -.1)], .035, tie), ball(.06, (s * .2, -.6, -.12), tie)


def thing_pouch():
    pouch(leather(), rope_()), coin((.72, -.55, -.7), (15, 10, 0), .25), coin((.5, -.72, -.62), (60, 0, -10), .25)


def thing_bundle():
    pouch(linen(), red())
    box((.42, .05, .38), (-.18, -.6, -.32), blue(), .02, (-8, 14, -14))
    for i in range(4):
        rod(.014, (-.35 + i * .1, -.66, -.1 - .03 * i), (-.35 + i * .1, -.64, -.18 - .03 * i), wax())


def thing_key():
    rod(.085, (0, 0, -.95), (0, 0, .45), brass()), ring(.33, .09, (0, 0, .8), brass(), (90, 0, 0))
    for x, z in ((-.33, .8), (.33, .8), (0, 1.13)):
        ball(.13, (x, 0, z), brass())
    lathe([(.1, 0), (.16, .05), (.16, .1), (.1, .15)], brass(), (0, 0, .35)), jewel(.15, (0, -.02, .8), ruby())
    for z, w in ((-.85, .45), (-.6, .34)):
        box((w, .1, .15), (w / 2, 0, z), brass(), .02)
    turned(40)


def seal(at, s):
    lathe([(s, 0), (s * 1.05, .04), (s * .9, .09), (s * .72, .09), (s * .68, .06), (.001, .06)], red(), at, (90, 0, 0), wave=.05, waves=7)
    lathe([(s * .4, .05), (s * .2, .1), (.001, .11)], red(), at, (90, 45, 0), n=4)


def thing_letter():
    box((1.9, .07, 1.25), (0, 0, 0), paper(), .02)
    plate([(-.93, .62), (.93, .62), (.1, -.08), (-.1, -.08)], .05, mat("fold", "d9c08a", .8, 0, .12, 4), (0, -.06, 0), .012)
    for s in (-1, 1):
        rod(.012, (s * .92, -.045, -.6), (s * .2, -.045, -.02), tan())
    seal((0, -.09, -.02), .27), turned(-9)


def thing_scroll():
    parchment(1.25, 1.5, .05)
    for z in (.78, -.78):
        lathe([(.17, -.68), (.17, .68)], paper(), (0, -.08, z), (0, 90, 0), bevel=.02), rod(.06, (-.85, -.08, z), (.85, -.08, z), wood())
        for s in (-1, 1):
            ball(.1, (s * .88, -.08, z), brass())
    for i, w in enumerate((.8, .9, .7, .85, .5)):
        tube([(-.45 + w * k / 8, -.13, .42 - i * .17 + .02 * sin(k * 2.4 + i)) for k in range(9)], .018, hide())
    seal((.32, -.12, -.42), .15), turned(8)


def thing_map():
    parchment(2, 1.5)
    f = -.2
    tube([(-.95, f, .35), (-.6, f, .1), (-.55, f, -.25), (-.2, f, -.35), (-.1, f, -.68)], .03, blue())
    for i in range(6):
        t = i / 5
        rod(.035, (-.35 + t * .85, f, .3 - .35 * t + .2 * sin(t * 5)), (-.27 + t * .85, f, .28 - .35 * t + .2 * sin(t * 5 + .3)), hide())
    for s in (-1, 1):
        rod(.045, (.62 - .13 * s, f, -.42), (.62 + .13 * s, f, -.16), red())
    for x, z in ((.35, .42), (.58, .5), (.8, .4)):
        plate([(x - .13, z - .1), (x + .13, z - .1), (x, z + .16)], .03, green(), (0, f, 0), .01)
    turned(-6)


def thing_potion():
    lathe([(.1, -.85), (.45, -.85), (.7, -.55), (.72, -.25), (.55, .05), (.4, .16)], ruby(), sub=1)
    glass = mat("glass", "dff4f2", .05, 0, 0, 2, .12, 0)
    lathe([(.42, .1), (.24, .3), (.2, .62), (.27, .68), (.27, .76), (.18, .78)], glass)
    lathe([(.19, 0), (.21, .26), (.17, .3)], tan(), (0, 0, .72))
    ring(.24, .04, (0, 0, .38), rope_(), (0, 0, 0)), ring(.23, .04, (0, 0, .44), rope_(), (0, 5, 0))
    box((.3, .03, .24), (.24, -.4, .18), paper(), .01, (-25, 14, 8))
    for x, z, r in ((-.3, -.05, .07), (-.42, -.25, .05), (-.36, -.42, .035)):
        ball(r, (x, -.52 - z * .1, z), wax(), (1, .3, 1.4))


def thing_ring():
    ring(.68, .1, (0, 0, -.2), gold(), (72, 0, 22), (1, 1, 1.5))
    lathe([(.16, 0), (.3, .12), (.33, .24), (.26, .26)], gold(), (0, -.05, .47)), jewel(.33, (0, -.05, .74), ruby(), (18, 0, 0), .8)
    for i in range(4):
        a = i * pi / 2 + pi / 4
        rod(.035, (.27 * cos(a), -.05 + .27 * sin(a), .6), (.24 * cos(a), -.05 + .24 * sin(a), .86), gold())


def thing_amulet():
    ring(.42, .08, (0, 0, -.35), gold()), lathe([(.4, 0), (.4, .06)], dark(), (0, .03, -.35), (90, 0, 0)), jewel(.34, (0, -.06, -.35), aqua())
    for i in range(8):
        a = 2 * pi * i / 8
        ball(.07, (.47 * cos(a), -.03, -.35 + .47 * sin(a)), gold())
    ring(.09, .03, (0, 0, .23), gold())
    for s in (-1, 1):
        chain([(s * .75 * sin(t * pi / 11) ** .8 if t else 0, .02, .3 + 1.1 * t / 11) for t in range(12)], .065, silver())


def thing_gem():
    n = 10
    v = [(.5 * cos(2 * pi * i / n), .5 * sin(2 * pi * i / n), .45) for i in range(n)] + [(.95 * cos(2 * pi * (i + .5) / n), .95 * sin(2 * pi * (i + .5) / n), .1) for i in range(n)]
    v += [(.5 * cos(2 * pi * i / n), .5 * sin(2 * pi * i / n), -.5) for i in range(n)] + [(0, 0, -1)]
    f = [tuple(range(n))]
    for i in range(n):
        k = (i + 1) % n
        f += [(i, n + i, k), (k, n + i, n + k), (n + i, 2 * n + i, 2 * n + k), (n + i, 2 * n + k, n + k), (2 * n + i, 3 * n, 2 * n + k)]
    put(mesh(v, f, mat("sapphire", "2f8df0", .05, 0, 0, 2, .3, 0), smooth=False), turn=(16, 0, 10))


def thing_coin(): coin((0, 0, 0), (74, 0, 14), 1)


def thing_torch():
    rod(.1, (0, 0, -1.5), (0, 0, .35), wood(), .13)
    lathe([(.14, 0), (.24, .08), (.27, .3), (.2, .5)], linen(), (0, 0, .2), wave=.04)
    for z in (.3, .45, .58):
        ring(.25, .035, (0, 0, z), hide(), (0, 6, 0))
    turned(24), torch_flame((.27, 0, .6), .8)


def thing_rope():
    for i in range(7):
        for x, r in ((0, .75 - .02 * (i % 2)),):
            ring(r - .05 * abs(i - 3) * .5, .085, (0, (i - 3) * .13, 0), rope_(), (90, 0, 0))
    for i in range(5):
        ring(.2, .06, (.0, -.0 + (i - 2) * .02, .74), mat("rope2", "a57c42", .8, 0, .5, 16), (0, 90 + (i - 2) * 9, 0), (1, 2.6, 1))
    tube([(.55, -.45, -.5), (.8, -.5, -.85), (1.05, -.4, -.8), (1.1, -.4, -.6)], .085, rope_())


def thing_tool():
    rod(.09, (0, 0, -1.4), (0, 0, .75), wood()), grip(-1.35, -.8, .105, hide(), hide())
    box((.62, .38, .36), (-.12, 0, .72), iron(), .05), box((.2, .46, .44), (-.5, 0, .72), steel(), .05)
    plate([(.18, .56), (.18, .88), (.72, .6), (.74, .54)], .3, steel(), bevel=.04), rod(.1, (0, 0, .85), (0, 0, .95), brass()), turned(36)


def thing_food():
    o = ball(.8, (-.15, .1, 0), mat("crust", "c47a2e", .55, 0, .35, 7), (1.2, .8, .62))
    for x in (-.6, -.15, .3):
        ball(.3, (x, -.32, .3), mat("crumb", "f0cd8c", .8, 0, .4, 12), (.28, .9, .5), (-40, 24, 0))
    v = plate([(-.1, 0), (1, 0), (1, .5), (-.1, .22)], .62, mat("cheese", "f5bd3a", .4, 0, .08, 4), (.25, -.62, -.52), .04)
    for x, z in ((.35, .12), (.7, .2), (.85, .36), (.6, .05)):
        ball(.075, (.25 + x, -.93, -.52 + z), mat("hole", "c98a1c", .6), (1, .3, 1))
    lathe([(.02, -.42), (.24, -.4), (.36, -.15), (.34, .08), (.16, .18), (.03, .12)], red(), (-.85, -.6, -.15), sub=1), rod(.025, (-.85, -.6, -.05), (-.8, -.6, .22), hide())


def thing_drink():
    lathe([(.6, -.8), (.62, -.7), (.55, .55), (.55, .62), (.47, .62)], pale(), n=12, angle=10)
    for z in (-.55, .35):
        belt(z, .63 if z < 0 else .585, .63 if z < 0 else .585, .15, iron())
    tube([(.55, 0, .35), (1.0, 0, .35), (1.05, 0, -.1), (.95, 0, -.5), (.58, 0, -.5)], .09, wood())
    for i in range(11):
        a = i * 2.4
        ball(.2, (.33 * cos(a), .33 * sin(a), .66 + .05 * sin(i * 3)), wax())
    ball(.26, (0, -.05, .78), wax()), ball(.13, (-.3, -.52, .5), wax(), (1, .7, 1.8))


def leaf(base, q, s, m, bend=.3):
    a = math.radians(q)

    def at(u, v):
        w = .3 * s * sin(pi * min(1, v * .93 + .05)) ** .8 * (u - .5) * 2
        z, x = v * 1.25 * s, w
        return (base[0] + x * cos(a) + z * sin(a), base[1] - bend * v * v - .12 * abs(u - .5), base[2] - x * sin(a) + z * cos(a))
    surf(at, 9, 14, m, .025)
    tube([Vector(at(.5, v / 8)) + Vector((0, -.03, 0)) for v in range(9)], .018 * s + .008, mat("vein", "a6cf6a", .5))


def thing_herb():
    light = mat("light", "68ad45", .5, 0, .25, 8)
    for q, s, m, y in ((-62, .8, green(), .1), (62, .8, green(), .1), (-32, 1, light, 0), (32, 1, light, 0), (0, 1.15, green(), .05)):
        leaf((0, y, -.45), q, s, m)
    for x in (-.12, 0, .12):
        tube([(x * .5, 0, -.35), (x, -.02, -.75), (x * 2, 0, -1.15)], .045, green())
    for z in (-.6, -.67, -.74):
        ring(.15, .035, (0, 0, z), rope_(), (0, 5, 0))
    for x, z in ((-.2, -.1), (.14, -.2), (0, .08)):
        ball(.1, (x, -.28, z), red())


def thing_bone():
    lathe([(.17, -.9), (.13, -.4), (.12, 0), (.13, .4), (.17, .9)], bone_(), sub=1)
    for s in (-1, 1):
        ball(.25, (-.18, 0, .98 * s), bone_()), ball(.25, (.18, 0, .98 * s), bone_())
    turned(48)


def thing_cloth():
    for i, m in enumerate((blue(), linen(), red())):
        z = -.5 + i * .38
        for k in (0, 1):
            surf(lambda u, v, k=k, z=z: ((u - .5) * 1.9, -.55 + 1.1 * v if v > .1 else -.55 - .02, z + k * .17 + .03 * sin(u * 8 + i) - .03 * (1 - v)), 18, 12, m, .13)
        surf(lambda u, v, z=z: ((u - .5) * 1.9, -.55 - .11 * sin(v * pi), z + .17 * v + .03 * sin(u * 8 + i)), 18, 8, m, .13)
    box((.24, .06, 1.2), (.0, -.72, -.05), gold(), .02), ball(.17, (0, -.75, .12), gold(), (1, .5, 1))


def thing_mask():
    def at(u, v):
        x = (u - .5) * 2
        w = .82 * smooth([(0, .38), (.35, .85), (.7, 1), (1, .8)], v)
        return (x * w, -.42 * (1 - x * x) ** .8 + .2 - .05 * v, -1 + 1.85 * v)
    surf(at, 22, 22, bone_(), .07)
    for s in (-1, 1):
        ball(.2, (s * .34, -.2, .2), black(), (1.15, .35, .6), (0, s * -14, s * 14))
        tube([(s * .1, -.3, .42), (s * .35, -.28, .5), (s * .66, -.08, .4)], .05, gold())
        tube([(s * .36, -.24, .02), (s * .38, -.24, -.2), (s * .3, -.24, -.42)], .035, red())
        lathe([(.13, 0), (.09, .28), (.01, .6)], red(), (s * .5, .02, .72), (0, s * 22, 0))
    lathe([(.02, .32), (.07, .1), (.12, -.2), (.03, -.27)], bone_(), (0, -.27, .1), sub=1)
    ball(.2, (0, -.2, -.5), black(), (1.2, .35, .3)), jewel(.13, (0, -.24, .62), ruby())


def thing_idol():
    s = stone()
    lathe([(.62, -1), (.62, -.85), (.5, -.78), (.5, -.7)], dark(), n=6, angle=10)
    lathe([(.42, -.75), (.5, -.5), (.42, -.1), (.3, .05)], s, sub=1), ball(.44, (0, 0, .42), s, (1, .85, 1))
    for q in (-1, 1):
        ball(.1, (q * .17, -.33, .48), core()), ring(.12, .035, (q * .17, -.33, .48), gold())
        lathe([(.12, 0), (.1, .25), (.01, .55)], gold(), (q * .3, 0, .68), (0, q * 28, 0))
        tube([(q * .4, 0, -.1), (q * .62, -.1, -.35), (q * .35, -.42, -.42), (q * .08, -.48, -.35)], .11, s)
    box((.26, .1, .06), (0, -.38, .22), dark(), .02), jewel(.16, (0, -.53, -.35), ruby())


def thing_box():
    w = mat("mahogany", "7a2f1c", .4, 0, .25, 5, stretch=(1, 6, 6))
    box((1.8, 1.05, .85), (0, 0, -.4), w, .04)
    o = lathe([(.525, -.9), (.525, .9)], w, (0, 0, .04), (0, 90, 0), bevel=.03)
    o.scale = (.75, 1, 1)
    for x in (-.78, 0, .78):
        belt_ = lathe([(.55, -.08), (.565, -.06), (.565, .06), (.55, .08)], brass(), (x, 0, .04), (0, 90, 0))
        belt_.scale = (.75, 1, 1)
        box((.16, 1.12, .86), (x, 0, -.4), brass(), .02)
    box((1.86, 1.1, .1), (0, 0, .02), brass(), .02), box((1.86, 1.1, .1), (0, 0, -.8), brass(), .02)
    box((.34, .12, .4), (0, -.58, -.06), gold(), .04), ball(.06, (0, -.65, -.02), black()), box((.05, .04, .14), (0, -.65, -.1), black(), .005)


# The studio -----------------------------------------------------------------

def studio():
    s = bpy.context.scene
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    s.render.engine = "CYCLES"
    try:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.compute_device_type = "OPTIX"
        prefs.get_devices()
        for d in prefs.devices:
            d.use = d.type == "OPTIX"
        s.cycles.device = "GPU"
    except Exception as e:  # The processor does it too, only slower.
        print("no graphics card:", e)
    s.cycles.samples = 96
    s.render.film_transparent = True
    s.render.resolution_x = s.render.resolution_y = SIZE
    s.render.image_settings.file_format, s.render.image_settings.color_mode = "PNG", "RGBA"
    s.view_settings.view_transform, s.view_settings.exposure = "Standard", .2
    w = bpy.data.worlds.new("w")
    s.world = w
    w.use_nodes = True
    nt = w.node_tree
    bg = next(n for n in nt.nodes if n.type == "BACKGROUND")
    # Light above and dark below, so that metal has something to mirror.
    at, part, ramp = nt.nodes.new("ShaderNodeTexCoord"), nt.nodes.new("ShaderNodeSeparateXYZ"), nt.nodes.new("ShaderNodeValToRGB")
    nt.links.new(at.outputs["Generated"], part.inputs[0]), nt.links.new(part.outputs["Z"], ramp.inputs[0]), nt.links.new(ramp.outputs[0], bg.inputs[0])
    e = ramp.color_ramp.elements
    e[0].position, e[0].color, e[1].position, e[1].color = .35, (.26, .22, .22, 1), .8, (.85, .87, .92, 1)
    bg.inputs[1].default_value = .95
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    s.collection.objects.link(cam)
    cam.data.type, cam.rotation_euler = "ORTHO", (math.radians(76), 0, math.radians(-10))
    s.camera = cam
    for at, power, size, colour in (((-3, -4, 4.5), 330, 2.2, (1, .94, .84)), ((4, -3, .5), 70, 3, (.7, .82, 1)), ((2.5, 4, 3.5), 420, 2, (1, .86, .66)), ((-4, 2.5, 0), 160, 2, (.6, .78, 1))):
        l = bpy.data.lights.new("l", "AREA")
        l.energy, l.size, l.color = power, size, colour
        o = bpy.data.objects.new("l", l)
        o.location = at
        o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()
        s.collection.objects.link(o)
    return cam


def frame(cam):
    """Fits the picture around what is there."""
    r = bpy.context.scene.render
    r.resolution_x = r.resolution_y = SIZE
    cam.rotation_euler = (math.radians(76), 0, math.radians(-10))
    bpy.context.view_layer.update()
    turn = cam.rotation_euler.to_matrix().inverted()
    dg = bpy.context.evaluated_depsgraph_get()
    xs, ys = [], []
    for o in things():
        e = o.evaluated_get(dg)
        me = e.to_mesh()
        for v in me.vertices:
            p = turn @ (e.matrix_world @ v.co)
            xs.append(p.x), ys.append(p.y)
        e.to_mesh_clear()
    cam.data.ortho_scale = max(max(xs) - min(xs), max(ys) - min(ys)) * 1.05
    cam.location = cam.rotation_euler.to_matrix() @ Vector(((max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2, 12))


ITEMS = {f.__name__.rstrip("_"): f for f in (
    chain_mail, greatsword, flail, javelin, dungeoneers_pack, gold_, leather_armor, chain_shirt, robe, shield, shortsword,
    dagger, shortbow, arrows, quarterstaff, mace, thieves_tools, holy_symbol, spellbook, burglars_pack, scholars_pack,
    priests_pack, thing_bundle, thing_key, thing_letter, thing_scroll, thing_book, thing_map, thing_potion, thing_ring,
    thing_amulet, thing_gem, thing_coin, thing_pouch, thing_blade, thing_shield, thing_torch, thing_rope, thing_tool,
    thing_food, thing_drink, thing_herb, thing_bone, thing_cloth, thing_mask, thing_idol, thing_box)}

# The dummy, and what it wears -------------------------------------------------

def dummy(m=None):
    """Grey, without a face, so that it can be anybody."""
    skin = m or mat("dummy", "a4abb3", .62, 0, .03, 3, .0, .12)
    joint = m or mat("joint", "6d757e", .55, 0, .03, 3, .0, .12)
    lathe([(.1, -.78), (.4, -.72), (.46, -.45), (.4, -.12), (.5, .3), (.5, .55), (.34, .74), (.14, .82)], skin, size=(1, .62, 1), sub=1)
    ring(.4, .03, (0, 0, -.14), joint, (0, 0, 0), (1, .62, 1))
    rod(.13, (0, 0, .7), (0, 0, 1.05), joint), ball(.36, (0, -.02, 1.38), skin, (.86, .95, 1.18))
    for s in (-1, 1):
        ball(.19, (s * .52, 0, .56), joint)
        rod(.155, (s * .54, 0, .54), (s * .84, 0, .1), skin, .125, .05), ball(.14, (s * .87, 0, .05), joint)
        rod(.125, (s * .89, 0, 0), (s * 1.06, -.12, -.46), skin, .09, .04), ball(.1, (s * 1.08, -.13, -.51), joint)
        ball(.15, (s * 1.12, -.17, -.66), skin, (.85, .95, 1.15))
        ball(.2, (s * .23, 0, -.76), joint)
        rod(.215, (s * .23, 0, -.8), (s * .29, 0, -1.55), skin, .155, .06), ball(.165, (s * .295, 0, -1.62), joint)
        rod(.155, (s * .3, 0, -1.68), (s * .33, 0, -2.42), skin, .1, .04), ball(.11, (s * .33, 0, -2.47), joint)
        ball(.19, (s * .35, -.13, -2.62), skin, (.8, 1.5, .6))


def cape():
    surf(lambda u, v: ((u - .5) * (1.15 + 1.5 * v ** .8), .34 + .16 * v + .07 * sin(u * 34) * v, .74 - 3.05 * v), 48, 24, red(), .05)


def clasp():
    surf(lambda u, v: ((.62 - .2 * v) * cos(2 * pi * u), (.44 - .16 * v) * sin(2 * pi * u), .5 + .3 * v), 40, 6, red(), .06, True)
    ring(.13, .04, (0, -.5, .56), gold()), ball(.1, (0, -.5, .56), ruby(), (1, .4, 1))


def straps():
    for s in (-1, 1):
        tube([(s * .36, .3, .72), (s * .36, -.05, .82), (s * .37, -.4, .55), (s * .4, -.42, .1), (s * .56, -.1, -.3)], .055, hide()), buckle((s * .375, -.47, .3), .07)


def necklace(end, r=.3):
    def fn():
        chain([(r * sin(2 * pi * t / 26), -.16 - .3 * abs(sin(pi * t / 26)) ** .7, .42 + .36 * cos(2 * pi * t / 26)) for t in range(27)], .035, gold())
        end()
    return fn


def pendant(): ring(.13, .035, (0, -.5, 0), gold()), jewel(.13, (0, -.5, 0), aqua())


def sun():
    old = things()
    sunburst(gold())
    bpy.context.view_layer.update()
    for o in things():
        if o not in old:
            o.matrix_world = Matrix.Translation((0, -.5, -.02)) @ Matrix.Scale(.26, 4) @ o.matrix_world


def pocket():
    belt(-.5, .54, .37, .13, hide()), buckle((0, -.41, -.5), .1), box((.3, .2, .36), (.36, -.38, -.62), leather(), .06), box((.32, .22, .16), (.36, -.38, -.5), tan(), .05), ball(.035, (.36, -.5, -.56), brass())


def band(): ring(.05, .025, (1.12, -.33, -.64), gold(), (90, 0, 0))


HAND, OTHER = (-1.12, -.2, -.66), (1.12, -.2, -.66)
# What is drawn, how far its picture is turned, where it goes, its size and how it leans.
LAYERS = {
    "cloak": (cape, 0, (0, 0, 0), 1, 0), "pack": (dungeoneers_pack, 0, (0, .75, .1), .82, 0), "body": None,
    "robe": (lambda: robe(-2.45, .92), 0, (0, 0, 0), 1, 0), "leather": (leather_armor, 0, (0, 0, 0), 1, 0),
    "shirt": (chain_shirt, 0, (0, 0, 0), 1, 0), "mail": (chain_mail, 0, (0, 0, 0), 1, 0), "straps": (straps, 0, (0, 0, 0), 1, 0),
    "clasp": (clasp, 0, (0, 0, 0), 1, 0), "amulet": (necklace(pendant), 0, (0, 0, 0), 1, 0), "symbol": (necklace(sun), 0, (0, 0, 0), 1, 0),
    "belt": (pocket, 0, (0, 0, 0), 1, 0), "mask": (thing_mask, 0, (0, -.36, 1.4), .4, 0),
    "greatsword": (greatsword, 45, HAND, .92, -4, .3), "flail": (flail, 38, HAND, .78, -4, .8), "javelin": (lambda: arrowless(), 0, HAND, 1, -2),
    "shortsword": (shortsword, 45, HAND, 1, -6, .22), "shortbow": (shortbow, 38, HAND, .95, 0, .06), "staff": (quarterstaff, 42, HAND, 1.15, -2, -.2),
    "mace": (mace, 42, HAND, .85, -6, .85), "blade": (dagger, 45, HAND, 1, -6, .2), "shield": (thing_shield, 0, (1.05, -.48, -.42), .72, 0),
    "steel": (shield, 0, (1.05, -.48, -.42), .72, 0), "torch": (thing_torch, 24, OTHER, .7, 5, .5), "ring": (band, 0, (0, 0, 0), 1, 0),
}


def arrowless():
    rod(.045, (0, 0, -1.7), (0, 0, 1.6), wood()), rod(.065, (0, 0, 1.5), (0, 0, 1.64), brass())
    blade(.6, .13, .05, steel(), 1.6, .8)
    for z in (1.3, 1.36, 1.42):
        ring(.055, .025, (0, 0, z), red(), (0, 0, 0))


def wear(name, cam):
    if LAYERS[name]:
        fn, was, at, size, lean, *up = LAYERS[name]
        fn()
        bpy.context.view_layer.update()
        turn = lambda q: Matrix.Rotation(math.radians(q), 4, "Y")
        m = Matrix.Translation(at) @ turn(lean) @ Matrix.Scale(size, 4) @ Matrix.Translation((0, 0, up[0] if up else 0)) @ turn(-was)
        for o in things():
            o.matrix_world = m @ o.matrix_world
        # The body hides what is behind it, except for what hangs on its back.
        if name not in ("cloak", "pack"):
            hole = bpy.data.materials.get("hole!") or bpy.data.materials.new("hole!")
            hole.use_nodes = True
            nt = hole.node_tree
            out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
            nt.links.new(nt.nodes.new("ShaderNodeHoldout").outputs[0], out.inputs[0])
            dummy(hole)
    else:
        dummy()
    s = bpy.context.scene
    s.render.resolution_x, s.render.resolution_y = 288, 384
    cam.rotation_euler = (math.radians(83), 0, math.radians(-7))
    cam.data.ortho_scale = 4.95
    cam.location = cam.rotation_euler.to_matrix() @ Vector((0, -.35, 12))


cam = studio()
os.makedirs(OUT, exist_ok=True)
failed = []
for name in ONLY or [*ITEMS, *("dummy_" + n for n in LAYERS)]:
    for o in things():
        bpy.data.objects.remove(o)
    try:
        if name.startswith("dummy_"):
            wear(name[6:], cam)
        else:
            ITEMS[name]()
            frame(cam)
        bpy.context.scene.render.filepath = os.path.abspath(os.path.join(OUT, name + ".png"))
        bpy.ops.render.render(write_still=True)
    except Exception as e:
        import traceback
        traceback.print_exc()
        failed.append(name)
print("FAILED:", failed)
