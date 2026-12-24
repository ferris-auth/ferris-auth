"""Generate Cargo web API metadata and the expected sparse index entry."""
from hashlib import sha256
from pathlib import Path
import io
import json
import struct
import tarfile
import tomllib

from crate_stage import INDEX, NAMES

PUBLIC = 'https://github.com/rust-lang/crates.io-index'


def frame(data):
    return struct.pack('<I', len(data)) + data


def prepare(name, version, archive):
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:gz') as crate:
        for notice in ('LICENSE', 'LICENSE-BETTER-AUTH.md'):
            path = f'{name}-{version}/{notice}'
            entries = [item for item in crate if item.name == path]
            if (len(entries) != 1 or not entries[0].isfile()
                    or crate.extractfile(entries[0]).read() != Path(notice).read_bytes()):
                raise ValueError('license notice mismatch')
        manifest = tomllib.load(crate.extractfile(f'{name}-{version}/Cargo.toml'))
    package = manifest['package']
    # Preserve the signed source release's original Cargo metadata in transit.
    legacy = version == '1.7.32-rust.8'
    registry = 'privatedevelopment' if legacy else 'ferris-auth'
    source = INDEX.replace('/ferris-auth/', '/privatedevelopment/') if legacy else INDEX
    if (package['name'] != name or package['version'] != version
            or package['publish'] != [registry]
            or 'target' in manifest or package.get('links')):
        raise ValueError('unexpected crate manifest')
    index = dict(name=name, vers=version, features=manifest.get('features', {}), deps=[])
    meta = dict(index, deps=[], license=package['license'], authors=package.get('authors', []))
    for kind, table in [('normal', 'dependencies'), ('dev', 'dev-dependencies'),
                        ('build', 'build-dependencies')]:
        for alias, spec in manifest.get(table, {}).items():
            actual = spec.get('package', alias)
            internal = actual in NAMES
            if (set(spec) - {'package', 'version', 'registry-index', 'features',
                             'optional', 'default-features'}
                    or spec.get('registry-index') != (source if internal else None)
                    or internal and (spec['version'] != '=' + version
                                     or NAMES.index(actual) >= NAMES.index(name))
                    or not internal and actual.startswith(('better-auth', 'ferris-auth'))):
                raise ValueError('unexpected dependency ' + alias)
            attrs = dict(kind=kind, optional=spec.get('optional', False), target=None,
                         features=spec.get('features', []), registry=None if internal else PUBLIC,
                         default_features=spec.get('default-features', True))
            meta['deps'].append(dict(attrs, name=actual, version_req=spec['version'],
                                     explicit_name_in_toml=alias if actual != alias else None))
            index['deps'].append(dict(attrs, name=alias, req=spec['version'],
                                      package=actual if actual != alias else None))
    index.update(cksum=sha256(archive).hexdigest(), yanked=False)
    return index, frame(json.dumps(meta).encode()) + frame(archive)


def bundle(version, archives):
    files = [f'{name}-{version}.crate' for name in NAMES]
    if set(files) != set(archives):
        raise ValueError('unexpected crate set')
    return {name: prepare(name, version, archives[file]) for name, file in zip(NAMES, files)}
