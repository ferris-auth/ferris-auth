from brand import wheel_assets
import json
import subprocess
from pathlib import Path
import re
import shutil
from archives import catalog, docs_snapshot, ensure_commits
from guides import navigation, render_guides, url
from icons import ICONS
from markup import article
from source import HOME, SLUGS, read_docs

OUT = Path('dist')


def template(name, **values):
    text = Path('templates', name+'.html').read_text()
    return re.sub('@@([a-z]+)@@', lambda m: values[m[1]], text)


def render(entry, pages, licenses, archived):
    out = OUT
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    if any(p.is_symlink() for p in Path("static").rglob("*")):
        raise ValueError("Unexpected asset symlink")
    shutil.copytree('static', out)
    base = dict(ICONS, repo=HOME, source=HOME+'/tree/'+rev,
                release=entry.link, install='cargo add ferris-auth',
                pin='cargo add ferris-auth@='+entry.tag[1:])
    editions = [('', 'Latest docs', pages)]
    for release, content, _ in archived:
        name = release.tag + (' (Gitea archive)' if release.historical else '')
        editions.append((release.tag, name, content))

    labels = {s: article(s, pages[s], entry.tag[1:])[0] for s in SLUGS[SLUGS.index('username'):SLUGS.index('phone-number')]}
    guides = ''.join(f'<a href="{url(s)}">{labels[s]}{ICONS["arrow"]}</a>' for s in labels)
    wheel, greeting = wheel_assets(out)
    home = template('home', **base, tag=entry.tag, guides=guides, wheel=wheel)
    (out/'index.html').write_text(template(
        'frame', **base, **navigation(editions, 'index', '', pages),
        title='Ferris Auth · Authentication for Rust', greeting=greeting, content=home))
    routes = render_guides(out, template, base, entry, rev, pages, editions)
    index = [{'tag': '', 'search': '/search.json', 'routes': routes}]
    for release, content, old_licenses in archived:
        version = release.tag
        routes = render_guides(out, template, base, release, release.sha, content, editions, version)
        (out/f'docs/{version}/licenses.txt').write_text(old_licenses)
        index.append({'tag': version, 'search': f'/docs/{version}/search.json', 'routes': routes})
    (out/'licenses.txt').write_text(licenses)
    (out/'versions.json').write_text(json.dumps(index))
    (out/'release.json').write_text(json.dumps(dict(
        tag=entry.tag, sha=entry.sha, main=rev,
        archives={release.tag: release.sha for release, _, _ in archived})))
    print('Rendered', len(SLUGS), 'guides for', entry.tag, 'and', len(archived), 'archives')


if __name__ == '__main__':
    releases = catalog()
    ensure_commits(releases)
    render(releases[0], *read_docs(lambda p: (Path("../..")/p).read_bytes()),
           [(release, *docs_snapshot(release)) for release in releases])
