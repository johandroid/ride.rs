"""Build the bounded ODbL planning graph. Usage: python tools/roads.py cataluna.osm.pbf roads.bin"""
import sys
import struct
import osmium

# Relative routing weights, not observations. Do not infer speeds from these costs.
weights = dict(motorway=95, trunk=78, primary=50, secondary=40, tertiary=35,
               residential=22, unclassified=25, living_street=12)
nodes, edges, ways, banned = {}, [], {}, set()
def inside(p):
    return p.valid() and 1.975 <= p.lon <= 2.24 and 41.365 <= p.lat <= 41.59

class Region(osmium.SimpleHandler):
    def way(self, way):
        tags = way.tags
        kind = tags.get('highway', '')
        cost = weights.get(kind.removesuffix('_link'))
        if not cost or tags.get('area') == 'yes':
            return
        if any(tags.get(k) in ('no','private','customers','delivery','agricultural','forestry')
               for k in ('motorcycle','motor_vehicle','vehicle','access')):
            return
        if kind.endswith('_link'):
            cost = 35
        one = tags.get('oneway', 'yes' if tags.get('junction')=='roundabout' or kind=='motorway' else 'no')
        prev = None
        for n in way.nodes:
            p = n.location
            if not inside(p):
                prev = None
                continue
            idx = nodes.setdefault(n.ref, (len(nodes), round(p.lon*1e6), round(p.lat*1e6)))[0]
            if prev is not None and prev != idx:
                wid = ways.setdefault(way.id, len(ways))
                if one != '-1':
                    edges.append((prev, idx, wid, cost))
                if one in ('-1','no','false','0'):
                    edges.append((idx, prev, wid, cost))
            prev = idx
        if way.id in ways and tags.get('name') in ('Avinguda del Vallès','Carrer de Pallars','Carrer del Pallars'):
            p = way.nodes[0].location
            if inside(p):
                print(tags['name'], p.lon, p.lat, one, way.id)

    def relation(self, rel):
        if rel.tags.get('type') != 'restriction':
            return
        ref = {m.role:m.ref for m in rel.members if m.type=='w' or (m.type=='n' and m.role=='via')}
        via = nodes.get(ref.get('via'))
        a, b = ways.get(ref.get('from')), ways.get(ref.get('to'))
        if via and a is not None and b is not None and a != b:
            banned.add((via[0], a, b, int(rel.tags.get('restriction','').startswith('only_'))))

Region().apply_file(sys.argv[1], locations=True, idx='sparse_mem_array')
print(len(nodes),len(edges),len(banned))
with open(sys.argv[2], 'wb') as out:
    out.write(struct.pack('<III',len(nodes),len(edges),len(banned)))
    for _,x,y in nodes.values():
        out.write(struct.pack('<ii',x,y))
    for row in sorted(edges):
        out.write(struct.pack('<IIIB', *row))
    for row in sorted(banned):
        out.write(struct.pack('<IIIB', *row))
