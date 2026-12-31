from . import manifests, feeds
from .transport import fetch, public_url, BUILTINS
from .versions import choose, external, marker, number


class Watch:
    def __init__(self, hosts=()):
        self.hosts = BUILTINS | set(hosts)
        self.cache = {}
        self.items = {}
        self.notes = set()
        self.skips = set()
        self.duplicates = 0
        self.locations = {}
        self.config_url = None

    def skip(self, reason):
        self.skips.add(str(reason))

    def note(self, reason):
        self.notes.add(str(reason))

    def check(self, key, current, track, load, location=None):
        try:
            if not number(current):
                raise ValueError
            if key not in self.cache:
                try:
                    self.cache[key] = load()
                except Exception:
                    self.cache[key] = None
                    raise
            result = self.cache[key]
            if result is None:
                return
            versions, url = result
            best = choose(current, versions, track)
            if best:
                m = marker(key, best)
                label = key.replace('@', '&#64;')
                if m in self.items:
                    self.duplicates += 1
                row = self.items.setdefault(m, (label, set(), best, url))
                row[1].add(current)
                src = str(location or 'scripts/watch_config.py')
                if not any(c in src for c in '\r\n`'):
                    self.locations.setdefault(m,set()).add(src)
        except Exception as exc:
            self.note(f'{key} skipped ({type(exc).__name__})')

    def scan(self, kind, path, *, track='stable', only=None, skip=(), public=(),
             lock=None, workspace=None):
        approved = set(only or ()) | set(public)
        try:
            found = set()
            rows = getattr(manifests, kind)(path, lock, workspace, approved, self.skip)
            for name, current in rows:
                found.add(name)
                if name in skip or (only is not None and name not in only):
                    self.skip(f"{kind} excluded by config")
                    continue
                self.check(f'{kind}:{name}', current, track,
                           lambda: getattr(feeds, kind)(name), path)
            if only is not None and set(only) - found - set(skip):
                self.note(f'{kind} expected public dependency missing or filtered in {path}')
        except Exception as exc:
            self.note(f'{kind} manifest incomplete ({type(exc).__name__})')

    def npm(self, path='package.json', **kw):
        self.scan('npm', path, **kw)

    def cargo(self, path='Cargo.toml', **kw):
        self.scan('cargo', path, **kw)

    def github(self, repo, current, track='stable', location=None):
        if not external(repo):
            return self.skip('excluded repository')
        self.check('github:'+repo, current, track, lambda: feeds.github(repo), location)

    def tool(self, name, current, url, parser, track='stable', location=None):
        def load():
            public_url(url, self.hosts)
            data, _ = fetch(url, self.hosts)
            return list(parser(data)), url
        if not external(name):
            return self.skip('excluded tool')
        self.check('tool:'+name, current, track, load, location)
