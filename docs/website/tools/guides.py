"""Render one edition with an independent search index and scoped navigation."""
import json
from markup import article
from source import HOME, SLUGS, path

ARCHIVE_GROUPS = {'index': 'Getting started', 'username': 'Identity',
                  'organization': 'Access control', 'jwt': 'Tokens and tools',
                  'phone-number': 'Limitations'}
GROUPS = {'index': 'Get Started', 'client': 'Concepts', 'username': 'Plugins',
          'phone-number': 'Limitations'}


def root(version):
    return '/docs/' + (version + '/' if version else '')


def url(slug, version='', available=SLUGS):
    return root(version) + (slug + '/' if slug != 'index' and slug in available else '')


def version_menu(editions, slug, current):
    entries = []
    for version, label, pages in editions:
        active = ' aria-current="true"' if version == current else ''
        entries.append(f'<li><a href="{url(slug, version, pages)}"{active}>{label}</a></li>')
    label = 'Docs version' if not current else current
    return f'<details class="versions"><summary>{label}</summary><ul>{"".join(entries)}</ul></details>'


def navigation(editions, slug, version, pages):
    return dict(versions=version_menu(editions, slug, version), docs=root(version),
                api=url('api', version, pages), plugins=url('username', version, pages),
                searchpath=search_path(version), licenses=license_path(version))


def license_path(version):
    return root(version)+'licenses.txt' if version else '/licenses.txt'


def search_path(version):
    return root(version)+'search.json' if version else '/search.json'


def render_guides(out, template, base, entry, rev, pages, editions, version=''):
    slugs = [s for s in SLUGS if s in pages]
    groups = GROUPS if 'client' in pages else ARCHIVE_GROUPS

    def section_for(s):
        return next(groups[k] for k in reversed(SLUGS[:SLUGS.index(s)+1]) if k in groups)

    def route(s):
        return url(s, version, pages)

    items = {s: article(s, pages[s], entry.tag[1:], historic=bool(version),
                        published=not entry.historical, route=route) for s in slugs}
    indexed = []
    for i, s in enumerate(slugs):
        title, text, body = items[s]
        indexed.append(dict(title=title, url=route(s), text=text))
        nav, previous = [], ''
        for k in slugs:
            group = section_for(k)
            if group != previous:
                nav.append(f'<small>{group}</small>')
                previous = group
            current = ' aria-current="page"' if s == k else ''
            nav.append(f'<a href="{route(k)}"{current}>{items[k][0]}</a>')

        def step(n):
            if not 0 <= n < len(slugs):
                return '<span></span>'
            k = slugs[n]
            label = ('← '+items[k][0]) if n < i else (items[k][0]+' →')
            return f'<a href="{route(k)}">{label}</a>'

        section = section_for(s)
        archive = ''
        if version:
            label = 'Archived Gitea release' if entry.historical else 'Archived release'
            archive = f'<p class="archive"><a href="{entry.link}">{label} {entry.tag} ↗</a></p>'
        data = dict(base, tag=entry.tag)
        content = template('article', **data, heading=title, body=body, links=''.join(nav),
                           path=path(s), file=HOME+'/blob/'+rev, section=section,
                           prev=step(i-1), next=step(i+1), archive=archive)
        folder = out/route(s).strip('/')
        folder.mkdir(parents=True, exist_ok=True)
        (folder/'index.html').write_text(template(
            'frame', **data, **navigation(editions, s, version, pages),
            title=title+' · Ferris Auth', greeting='', content=content))
    (out/search_path(version)[1:]).write_text(json.dumps(indexed))
    return [row['url'] for row in indexed]
