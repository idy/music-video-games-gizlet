"""Retopologize the CC0 Grab3D Cute Penguin for the two moving dance joints.

Pass the original cute-penguin.glb as the sole argument. The game includes the
result, so building and playing never invoke this script or fetch the model.
"""
from hashlib import sha256
from math import sin, cos, pi, sqrt
from pathlib import Path
import json
import struct
import sys

DIGEST = '3a5ef4058e4418b3525266e52af57c59a21b158f861e43390c2ac03352a7ed32'
OUTPUT = Path(__file__).resolve().parents[1] / 'src/penguin/chick.bin'


def geometry(path):
    raw = path.read_bytes()
    if sha256(raw).hexdigest() != DIGEST:
        raise ValueError("Expected Grab3D's 2026-09-26 cute-penguin.glb")
    n, tag = struct.unpack_from('<I4s', raw, 12)
    assert tag == b'JSON'
    gltf = json.loads(raw[20:20+n])
    buf = memoryview(raw)[28+n:]

    def read(i, fmt):
        a = gltf['accessors'][i]
        v = gltf['bufferViews'][a['bufferView']]
        pos = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        assert 'byteStride' not in v
        return list(struct.iter_unpack(fmt, buf[pos:pos+struct.calcsize(fmt)*a['count']]))

    primitive = gltf['meshes'][0]['primitives'][0]
    verts = read(primitive['attributes']['POSITION'], '<fff')
    idx = read(primitive['indices'], '<H')
    return [[verts[i] for i, in idx[k:k+3]] for k in range(0, len(idx), 3)]


def section(tris, y, center):
    # Intersect triangles with a horizontal plane. Sample the first skin
    # crossing: a second crossing would pick the outer edge of a flipper.
    spans = []
    for tri in tris:
        points = []
        for (ax, ay, az), (bx, by, bz) in zip(tri, tri[1:] + tri[:1]):
            if (ay <= y) != (by <= y):
                f = (y-ay)/(by-ay)
                points.append((ax+(bx-ax)*f, az+(bz-az)*f-center))
        if len(points) == 2:
            (x,z), (ex,ez) = points
            spans.append((x,z,ex-x,ez-z))

    def ray(theta):
        u, v = sin(theta), cos(theta)
        dist = []
        for x,z,dx,dz in spans:
            det = u*dz - v*dx
            if abs(det) < 1e-10:
                continue
            f = (x*v-z*u)/det
            r = (x*dz-z*dx)/det
            if r > 0 and -1e-6 <= f <= 1+1e-6:
                dist.append(r)
        if not dist:
            raise ValueError((y,theta))
        return min(dist)
    return [ray(pi*j/16) for j in range(17)]


def bake(tris):
    table = []
    for head in (False, True):
        for i in range(17):
            lat = pi*(i/16-0.5)
            h = sin(lat)
            if i in (0,16):
                table.extend([0]*17)
                continue
            if head:
                y = .366 + .109*h
                center = .011
                # Round the underside beneath the cheeks, where the source
                # mesh continues into the torso. The scarf hides this joint.
                taper = sqrt(1-min(0,h+.057)**2)
                if h < 0:
                    taper *= 1 + h*.055
            else:
                y = .179 + .134*h
                center = -.010
                taper = 1-(.42 if h<0 else .66)*h*h
            r = section(tris,y,center)
            if head and .296 < y < .392:
                # Bridge the bill root. The animated beak is a separate part.
                for j in range(3):
                    r[j] = r[3]+(3-j)*min(.002,(r[3]-r[4])*.45)
            if not head:
                # Remove the fused shoulder and tail from the dance mesh.
                for j in range(6,11):
                    r[j] = min(r[j], (r[5]+r[11])*.527)
                for j in range(14,17):
                    r[j] = min(r[j], r[13]*1.025)
            # Mirror the sample to keep the cheek landmarks balanced. Store
            # radii at 10 micrometre precision, with no source texture atlas.
            table.extend(round(d*taper*100000) for d in r)
    assert len(table)==2*17*17 and min(table)==0 and max(table)<17000
    return struct.pack('<578H', *table)


if __name__ == '__main__':
    OUTPUT.write_bytes(bake(geometry(Path(sys.argv[1]))))
    print(OUTPUT, OUTPUT.stat().st_size, 'bytes')
