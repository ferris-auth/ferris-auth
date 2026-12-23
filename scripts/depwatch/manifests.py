from pathlib import Path
import json
import tomllib
from urllib.parse import urlsplit
from .versions import external, number

PUBLIC = 'registry+https://github.com/rust-lang/crates.io-index'


def read(path):
    return tomllib.loads(Path(path).read_text())


def deps(data, fields):
    for group in fields:
        yield from data.get(group, {}).items()


def npm(path, lock, workspace, approved, skip):
    f = Path(path)
    doc = json.loads(f.read_text())
    base = Path(workspace or path)
    p = Path(lock or base.with_name('package-lock.json'))
    data = json.loads(p.read_text()) if p.exists() else {}
    sub = f.parent.relative_to(p.parent)
    for name, req in deps(doc, ['dependencies','devDependencies','optionalDependencies']):
        if not external(name) or (name.startswith('@') and name not in approved):
            skip("non-public, unsupported or unapproved dependency")
            continue
        if not req or req.startswith(('file:', 'link:', 'npm:', 'workspace:', 'git', 'http', '.')):
            skip("non-public, unsupported or unapproved dependency")
            continue
        row = None
        for parent in [sub, *sub.parents]:
            key = (parent / 'node_modules' / name).as_posix()
            row = data.get('packages', {}).get(key)
            if row is not None:
                break
        if row is None:
            row = data.get('dependencies', {}).get(name)
        if row is not None:
            u = urlsplit(row.get('resolved',''))
            if (row.get('link') or row.get('name', name) != name or u.scheme != 'https'
                    or u.netloc != 'registry.npmjs.org'):
                skip("non-public, unsupported or unapproved dependency")
                continue
            yield name, row.get('version')
        elif name in approved:
            yield name, req
        else:
            skip("npm dependency without public lock evidence")


def cargo(path, lock, workspace, approved, skip):
    doc = read(path)
    root = read(workspace) if workspace else doc
    inherited = root.get('workspace', {}).get('dependencies', {})
    p = Path(lock or Path(workspace or path).with_name('Cargo.lock'))
    pkgs = read(p)['package'] if p.exists() else []
    parent = doc.get('package', {}).get('name')
    linked = {d for x in pkgs if x['name'] == parent and 'source' not in x
              for d in x.get('dependencies', [])}
    fields = ['dependencies','dev-dependencies','build-dependencies']
    inputs = [doc, *doc.get('target', {}).values(), doc.get('workspace', {})]
    for table in inputs:
        for alias, spec in deps(table, fields):
            if isinstance(spec, dict) and spec.get('workspace'):
                spec = inherited[alias]
            d = spec if isinstance(spec, dict) else {'version': spec}
            name = d.get('package', alias)
            if not external(name) or set(d) & {'git','registry','path','registry-index'}:
                skip("non-public, unsupported or unapproved dependency")
                continue
            matches = [x['version'] for x in pkgs if x['name'] == name and x.get('source') == PUBLIC]
            if len(matches) > 1:
                matches = [v for v in matches if f'{name} {v}' in linked]
            if len(matches) == 1:
                yield name, matches[0]
            elif name in approved or any(x["name"] == name and x.get("source")==PUBLIC for x in pkgs):
                yield name, None if pkgs else d.get('version','').removeprefix('=')
            else:
                skip("Cargo dependency without public lock evidence")
