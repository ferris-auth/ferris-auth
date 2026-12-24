"""Exercise the generated index and downloads with a disposable Cargo consumer."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from crate_stage import INDEX, NAMES


def resolve(root, version, archives, prepared):
    private = root/'private'
    index = private/'index/fe/rr'
    index.mkdir(parents=True)
    for name, (record, _) in prepared.items():
        file = f'{name}-{version}.crate'
        (private/file).write_bytes(archives[file])
        (index/name).write_text(json.dumps(record) + '\n')
    (root/'.cargo').mkdir()
    (root/'.cargo/config.toml').write_text(f"""
[registries.privatedevelopment]
index = "{INDEX}"
[source.privatedevelopment]
registry = "{INDEX}"
replace-with = "fixture"
[source.fixture]
local-registry = "private"
""")
    (root/'Cargo.toml').write_text(f"""
[package]
name = "consumer"
version = "0.0.0"
edition = "2024"
[dependencies]
ferris-auth = {{version = "={version}", registry = "privatedevelopment", features = ["sea-orm"]}}
""")
    (root/'src').mkdir()
    (root/'src/lib.rs').touch()
    data = subprocess.check_output(['cargo', 'metadata', '--offline', '--format-version=1',
                                    '--filter-platform', 'x86_64-unknown-linux-gnu'],
                                   cwd=root)
    packages = [p for p in json.loads(data)['packages'] if p['name'] in NAMES]
    if len(packages) != 7 or any(p['version'] != version or p['source'] != INDEX
                                 for p in packages):
        raise ValueError('incorrect private package resolution')


if __name__ == '__main__':
    from crate_stage import stage, CARGO
    from crate_meta import bundle
    from patch import git, plan, local
    version = plan(local(), git('rev-parse', 'HEAD'))[1:]
    with TemporaryDirectory() as folder:
        workspace = Path(folder)/'src'
        workspace.mkdir()
        stage(workspace, git('rev-parse', 'HEAD'), version)
        subprocess.run(CARGO, cwd=workspace, check=True)
        archives = {p.name: p.read_bytes() for p in workspace.glob('target/package/*.crate')}
        resolve(Path(folder)/'consumer', version, archives, bundle(version, archives))
