"""Validate rendered guides and all local navigation before uploading."""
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


assert not any(f.is_symlink() for f in out.rglob('*'))
index = json.loads((out/'search.json').read_bytes())
assert [row['url'] for row in index] == [url(s) for s in SLUGS]
for route in ['/']+[url(s) for s in SLUGS]:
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
