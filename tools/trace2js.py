#!/usr/bin/env python3
"""Empaqueta trazas gzip de `economia --trace` como scripts para viewer/index.html.

El visor se abre desde file://, donde fetch() está bloqueado; por eso cada traza viaja como un <script> que deja el
gzip en base64 en window.DL_TRACES[clave] y el navegador lo descomprime con DecompressionStream.

    tools/trace2js.py viewer/society/data/raw/*.trace.json.gz      → viewer/society/data/<clave>.js
"""
import base64, gzip, os, sys

out = os.path.join(os.path.dirname(__file__), '..', 'viewer', 'society', 'data')
for path in sys.argv[1:]:
    name = os.path.basename(path)
    key = name.split('.')[0]
    raw = open(path, 'rb').read()
    if not name.endswith('.gz'):
        raw = gzip.compress(raw, 9)
    b64 = base64.b64encode(raw).decode()
    dst = os.path.join(out, f'{key}.js')
    with open(dst, 'w') as f:
        f.write(f'(window.DL_TRACES=window.DL_TRACES||{{}})["{key}"]="{b64}";\n')
    print(f'{dst}: {len(b64) / 1e6:.2f} MB')
