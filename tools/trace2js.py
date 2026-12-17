#!/usr/bin/env python3
"""Packs gzip traces from `economia --trace` as scripts for viewer/index.html.

The viewer is opened from file://, where fetch() is blocked; so each trace travels as a <script> that puts the
gzip in base64 in window.DL_TRACES[key] and the browser decompresses it with DecompressionStream.

    tools/trace2js.py viewer/society/data/raw/*.trace.json.gz      → viewer/society/data/<key>.js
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
