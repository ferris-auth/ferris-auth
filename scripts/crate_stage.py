"""Package the reserved tree offline, outside the checkout and without keys."""
import io
import re
import subprocess
import tarfile
from pathlib import Path
from tempfile import TemporaryDirectory

from patch import BASE
from patch_gate import SERVER

API = SERVER + '/api/packages/privatedevelopment/cargo'
INDEX = 'sparse+' + API + '/'
FIRST_FERRIS = ('ferris-auth-core', 'ferris-auth-api-key', 'ferris-auth-oauth-provider',
                'ferris-auth-mcp', 'ferris-auth-passkey', 'ferris-auth-sea-orm-adapter',
                'ferris-auth')
OLD_NAMES = tuple(n.replace("ferris-auth", "better-auth", 1) for n in FIRST_FERRIS)
NAMES = ('ferris-auth-core', 'ferris-auth-api-key', 'ferris-auth-sea-orm-adapter',
         'ferris-auth-oauth-provider', 'ferris-auth-mcp', 'ferris-auth-passkey',
         'ferris-auth')


def manifest_names(version):
    # A retry must reproduce the original release body byte for byte.
    return FIRST_FERRIS if version == '1.7.32-rust.8' else NAMES


CARGO = ['cargo', 'package', '--workspace', '--registry', 'privatedevelopment',
         '--frozen', '--no-verify', '--exclude-lockfile']


def stage(root, sha, version):
    if not re.fullmatch(r'[a-f0-9]{40}', sha) or not re.fullmatch(
            re.escape(BASE) + r'-rust\.[1-9][0-9]*', version):
        raise ValueError('invalid package target')
    data = subprocess.check_output(['git', 'archive', sha, 'Cargo.toml', 'Cargo.lock',
                                    'packages', 'LICENSE', 'LICENSE-BETTER-AUTH.md'])
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        if any(not (p.isdir() or p.isfile()) for p in tar):
            raise ValueError('unexpected source link')
        tar.extractall(root, filter='data')
    (root/'.cargo').mkdir()
    (root/'.cargo/config.toml').write_text(
        f'[registries.privatedevelopment]\nindex = "{INDEX}"\ncredential-provider = "cargo:token"\n')
    manifest = root/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace(f'"{BASE}"', f'"{version}"')
                        .replace('publish = false', 'publish = ["privatedevelopment"]'))
    lock = root/'Cargo.lock'
    body, n = re.subn(r'(name = "ferris-auth[^"]*"\nversion = ")' + re.escape(BASE) + '"',
                      rf'\g<1>{version}"', lock.read_text())
    if n != len(NAMES):
        raise ValueError('workspace lock mismatch')
    lock.write_text(body)
    for path in root.glob('packages/*/Cargo.toml'):
        path.write_text(re.sub(r'\bpath\s*=\s*"\.\./',
            f'version = "={version}", registry = "privatedevelopment", path = "../',
            path.read_text()))


def build(sha, version):
    with TemporaryDirectory() as folder:
        root = Path(folder)
        stage(root, sha, version)
        source = subprocess.check_output(['tar', 'cf', '-', '.'], cwd=root)
        packed = subprocess.check_output([
            'docker', 'run', '--rm', '--network=none', '-i', '-w', '/build',
            'rust:1.100.1-trixie', 'sh', '-ec',
            'tar xf - && ' + ' '.join(CARGO) + ' && tar cf - target/package/*.crate'
        ], input=source)
        with tarfile.open(fileobj=io.BytesIO(packed)) as files:
            return {Path(p.name).name: files.extractfile(p).read()
                    for p in files if p.isfile()}
