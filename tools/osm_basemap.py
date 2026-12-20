"""Offline preparation only. Run with osmium 4.4 and shapely 2.2 on a Catalonia extract.
Output is an ODbL derivative. Never include personal routes in this file.
"""
import collections
import gzip
import json
import sys
import osmium as osm
from shapely.geometry import LineString, Polygon

groups = collections.defaultdict(list)
labels = []
for item in osm.FileProcessor(sys.argv[1]).with_locations().with_filter(
    osm.filter.KeyFilter("highway","natural","waterway","landuse","leisure","place","railway")):
    if item.is_relation() or (item.is_way() and len(item.nodes)<2):
        continue
    p = item if item.is_node() else item.nodes[0]
    if not (1.975 < p.lon < 2.26 and 41.345 < p.lat < 41.61):
        continue
    t = item.tags
    if item.is_node():
        if t.get("place") in ("city","town","village","suburb") and "name" in t:
            labels.append([p.lon,p.lat,t["name"],t["place"]])
        continue
    road = t.get('highway','').split('_')[0]
    if road in ('motorway','trunk'):
        kind = 'motorway'
    elif road in ('primary','secondary','tertiary'):
        kind = 'artery'
    elif road in ('residential','unclassified','living'):
        kind = 'street'
    elif t.get('natural') == 'coastline':
        kind = 'coast'
    elif t.get('waterway') in ('river','stream','canal'):
        kind = 'river'
    elif t.get('railway') == 'rail':
        kind = 'rail'
    elif item.is_closed() and (t.get('natural') in ('wood','scrub','grassland','water') or t.get('landuse') in ('forest','grass','meadow') or t.get('leisure') == 'park'):
        kind = 'water' if t.get('natural') == 'water' else 'park'
    else:
        continue
    points = [(n.lon,n.lat) for n in item.nodes]
    if kind in ('park','water'):
        if len(points)<4 or Polygon(points).area<0.000001:continue
    line = LineString(points).simplify(.000008)
    coords = [[round(x,6),round(y,6)] for x,y in line.coords]
    if kind in ('park','water'):
        if len(coords)<4:continue
        coords = [coords]
    groups[kind].append(coords)
features = [dict(type='Feature',properties={'kind':k},geometry={'type':'MultiPolygon' if k in ('park','water') else 'MultiLineString','coordinates':v}) for k,v in groups.items()]
for x,y,name,place in labels:
    features.append(dict(type='Feature',properties={'kind':place,'name':name},geometry={'type':'Point','coordinates':[x,y]}))
with gzip.GzipFile(sys.argv[2], 'wb',mtime=0) as f:
    f.write(json.dumps(dict(type='FeatureCollection',features=features),separators=(',',':')).encode())
print({k:len(v) for k,v in groups.items()},len(labels))
