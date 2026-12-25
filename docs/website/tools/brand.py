"""Bundle the wheel controls and inline a reviewed, static fallback."""
from hashlib import sha256
import json
from pathlib import Path


def wheel_assets(out):
    assets = out / 'assets/wheel'
    source = Path('brand')
    colors = json.loads((source / 'palette.json').read_text())
    bundle = '\n'.join((
        f'const wheelColors = {json.dumps(colors, sort_keys=True)};',
        (source / 'motion.js').read_text(),
        (source / 'turn.js').read_text(),
        'attachWheel(wheelMotion(), wheelColors);',
    )).encode()
    version = sha256(bundle).hexdigest()[:16]
    name = f'wheel.{version}.js'
    (assets / name).write_bytes(bundle)
    svg = (assets / 'light.svg').read_text()
    inline = svg.replace('<title>Ferris Auth Ferris wheel</title>\n', '', 1)
    return inline, f'<script type="module" src="/assets/wheel/{name}"></script>'
