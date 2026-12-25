"""Validate rendered guides and all local navigation before uploading."""
from hashlib import sha256
from html.parser import HTMLParser
import json
from pathlib import Path
from markup import inline
from source import SLUGS, read_docs
from build import url

out = Path('dist')


class Check(HTMLParser):
    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key not in ('src', 'href'):
                continue
            if key == 'href' and value.startswith(('https://', '#')):
                continue
            assert value.startswith('/') and not value.startswith('//'), value
            dest = out/value[1:]
            assert dest.resolve().is_relative_to(out.resolve())
            if dest.is_dir():
                dest = dest/'index.html'
            assert dest.is_file(), dest


assets = out / 'assets/wheel'
assert (assets / 'light.svg').is_file() and (assets / 'dark.svg').is_file()
module, = assets.glob('wheel.*.js')
assert module.name == f'wheel.{sha256(module.read_bytes()).hexdigest()[:16]}.js'
home = (out / 'index.html').read_text()
assert module.name in home and 'id="wheel-control"' in home

assert not any(f.is_symlink() for f in out.rglob('*'))
editions = json.loads((out/'versions.json').read_bytes())
release = json.loads((out/'release.json').read_bytes())
assert editions[0] == dict(tag='', search='/search.json', routes=[url(s) for s in SLUGS])
assert [e['tag'] for e in editions[1:]] == list(release['archives'])
routes = ['/']
for edition in editions:
    version = edition['tag']
    if version:
        assert (out/f'docs/{version}/licenses.txt').is_file()
        assert edition['search'] == f'/docs/{version}/search.json'
        assert edition['routes'] == [url(slug, version) for slug in SLUGS
                                     if url(slug, version) in edition['routes']]
        assert edition['routes'][0] == url('index', version)
    assert [row['url'] for row in json.loads((out/edition['search'][1:]).read_bytes())] == edition['routes']
    for route in edition['routes']:
        assert f'data-search="{edition["search"]}"' in (out/route[1:]/'index.html').read_text()
    routes.extend(edition['routes'])
assert len(routes) == len(set(routes))
for route in routes:
    text = (out/route[1:]/'index.html').read_text()
    assert '@@' not in text and text.count('<h1>') == 1
    parser = Check()
    parser.feed(text)
    parser.close()
assert '<img' not in inline('<img src=x>')
try:
    inline('[x](javascript:x)')
except ValueError:
    pass
else:
    raise AssertionError('Unsupported link allowed')
try:
    read_docs(lambda p: b'changed' if p == 'LICENSE' else (Path('../..')/p).read_bytes())
except ValueError as error:
    assert 'Unreviewed' in str(error)
else:
    raise AssertionError('Modified docs accepted')
print('Navigation, search index, asset paths, markup and content guards passed')
