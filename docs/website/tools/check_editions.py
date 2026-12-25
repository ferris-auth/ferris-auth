"""Compare edition manifests against paths derived from the generated site."""
import json
from guides import search_path, url
from source import SLUGS, TAG


def safe_file(root, path):
    canonical = path.resolve(strict=True)
    if canonical != path.absolute() or not canonical.is_relative_to(root) or not canonical.is_file():
        raise ValueError('Site file must stay inside the generated site')
    return canonical


def version_dirs(root):
    tags = [child.name for child in (root/'docs').iterdir()
            if child.is_dir() and child.name not in SLUGS]
    if any(not TAG.fullmatch(tag) for tag in tags):
        raise ValueError('Invalid edition directory')
    return sorted(tags, key=lambda tag: tuple(map(int, TAG.fullmatch(tag).groups())), reverse=True)


def editions(root):
    if root.is_symlink() or any(file.is_symlink() for file in root.rglob('*')):
        raise ValueError('Unexpected site symlink')
    root = root.resolve(strict=True)
    versions = version_dirs(root)
    release = json.loads(safe_file(root, root/'release.json').read_bytes())
    if list(release['archives']) != versions:
        raise ValueError('Release manifest does not match edition directories')
    declared = json.loads(safe_file(root, root/'versions.json').read_bytes())
    expected, files = [], []
    for version in ['', *versions]:
        routes = [url(s, version) for s in SLUGS]
        pairs = [(route, root/route[1:]/'index.html') for route in routes]
        if version:
            safe_file(root, root/'docs'/version/'licenses.txt')
            pairs = [(route, path) for route, path in pairs if path.is_file()]
        if not pairs or pairs[0][0] != url('index', version):
            raise ValueError('Edition needs a docs index')
        search = search_path(version)
        expected.append(dict(tag=version, search=search, routes=[route for route, _ in pairs]))
        files.append((root/search[1:], pairs))
    if declared != expected:
        raise ValueError('Edition manifest does not match generated paths')

    pages = [safe_file(root, root/'index.html').read_text()]
    for edition, (search_file, pairs) in zip(expected, files, strict=True):
        records = json.loads(safe_file(root, search_file).read_bytes())
        if [row['url'] for row in records] != edition['routes']:
            raise ValueError('Search index does not match its edition')
        for _, path in pairs:
            text = safe_file(root, path).read_text()
            if f'data-search="{edition["search"]}"' not in text:
                raise ValueError('Guide references the wrong search index')
            pages.append(text)
    return pages
