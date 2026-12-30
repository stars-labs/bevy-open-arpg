#!/usr/bin/env python3
"""Seal the deployed runtime files into a reproducible service-worker manifest."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path

TOKEN = '/* BUILD_MANIFEST */ null'
EXCLUDED = {'sw.js', 'asset-manifest.json', 'build.json', 'release-index.json', 'share.jpg', 'update-size-report.json', '.nojekyll'}


# These shrink to less than half. The page's worker unpacks them before it keeps them, so
# what is counted and checked on the way is the packed file.
PACKED = {'.bin', '.cloak', '.fig', '.forms', '.ttf', '.wgsl'}

# How the paths of the files begin that the title needs, below assets/. `TITLE` in
# src/web.rs draws the same line, and a test there compares them.
TITLE = ('fonts/', 'images/ui/', 'shaders/', 'audio/ui_', 'audio/music_menu_')


def resource_group(path: str):
    asset = path.removeprefix('assets/')
    if path.startswith('THIRD_PARTY_NOTICES/') or (asset != path and path.endswith(('.txt', '.md', '.json'))):
        return 'optional'
    return 'core' if asset == path or asset.startswith(TITLE) else 'combat'


def generate(root: Path, revision: str, template: Path):
    files = []
    for path in sorted(root.rglob('*')):
        if not path.is_file():
            continue
        relative = path.relative_to(root).as_posix()
        if relative in EXCLUDED or relative.startswith(('_resources/', '_releases/')):
            continue
        data = path.read_bytes()
        packed = gzip.compress(data, 9, mtime=0) if path.suffix in PACKED else data
        smaller = len(packed) < len(data) * 0.9
        data = packed if smaller else data
        digest = hashlib.sha256(data).hexdigest()
        url = f'_resources/{digest}/{path.name}'
        entry = {'path': relative, 'sha256': digest, 'bytes': len(data),
                 'group': resource_group(relative), 'url': url}
        immutable = root / url
        immutable.parent.mkdir(parents=True, exist_ok=True)
        immutable.write_bytes(data)
        if smaller:
            entry['packed'] = 'gzip'
        if relative.endswith('.wasm'):
            entry['encoding'] = 'raw'
        elif relative.endswith('.wasm.gz'):
            entry['encoding'] = 'gzip'
        files.append(entry)
    if not any(f['path'] == 'index.html' for f in files):
        raise ValueError('index.html is required')
    source = template.read_text()
    canonical = json.dumps({'files': files, 'worker': hashlib.sha256(source.encode()).hexdigest()}, sort_keys=True, separators=(',', ':'))
    manifest = {'version': hashlib.sha256(canonical.encode()).hexdigest(),
                'revision': revision, 'files': files}
    if source.count(TOKEN) != 1:
        raise ValueError('SW template must contain exactly one manifest placeholder')
    serialized = json.dumps(manifest, separators=(',', ':'))
    (root / 'asset-manifest.json').write_text(serialized + '\n')
    (root / '_releases').mkdir(exist_ok=True)
    (root / '_releases' / (manifest['version'] + '.json')).write_text(serialized + '\n')
    (root / 'sw.js').write_text(source.replace(TOKEN, serialized))
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path)
    parser.add_argument('--revision', required=True)
    parser.add_argument('--template', type=Path, default=Path('tools/sw-template.js'))
    args = parser.parse_args()
    generate(args.root, args.revision, args.template)
