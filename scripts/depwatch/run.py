"""CLI from repo root. The owner configuration is reviewed default-branch code."""
from pathlib import Path
import os
import sys

token = os.environ.pop('WATCH_TOKEN', '')
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from depwatch.collect import Watch
from depwatch.issues import client, group, publish
import watch_config as config


def main():
    write = sys.argv[1:] == ['--write']
    if sys.argv[1:] and not write:
        raise ValueError('arguments')
    if write and (os.getenv('WATCH_REPO') != config.REPO
                  or os.getenv('WATCH_REF') != 'refs/heads/'+config.BRANCH
                  or os.getenv('WATCH_EVENT') not in ('schedule','workflow_dispatch')
                  or not token):
        raise ValueError('workflow context or job token')
    watch = Watch(getattr(config, 'PUBLIC_HOSTS', ()))
    watch.config_url = (f'https://privatedevelopment.xyz/{config.REPO}/src/branch/'
                        f'{config.BRANCH}/scripts/watch_config.py')
    try:
        config.collect(watch)
    except Exception as exc:
        watch.note(f'collector stopped ({type(exc).__name__})')
    print(watch.duplicates, 'duplicate candidates combined')
    for note in sorted(watch.skips):
        print('Excluded:', ' '.join(note.split())[:180])
    for note in sorted(watch.notes):
        print('Skipped:', ' '.join(note.split())[:180])
    print(len(watch.cache), 'feeds;', len(watch.items), 'available updates')
    if not watch.cache:
        watch.note('empty')
        print('No feeds attempted. Check allowlists, paths, lockfiles and current pins.')
    if write:
        result = publish(watch, client(config.REPO, token))
        print('Issue result:', result, '(0 unchanged, -1 confirmed by recheck)')
    elif watch.items:
        print(group(watch, set())['body'])
    return int(bool(watch.notes))


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Exception as exc:
        print('Dependency watch failed:', type(exc).__name__,
              'Check branch, API availability, quotas and job issue permissions. Rerun after inspection.')
        sys.exit(1)
