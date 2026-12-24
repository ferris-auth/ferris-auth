import hashlib
import json
import subprocess
from pathlib import Path
import re
import shutil
from icons import ICONS
from markup import article
from source import HOME, SLUGS, release, read_docs, path

OUT = Path('dist')


def url(s):
    return '/docs/' if s == 'index' else '/docs/'+s+'/'


def template(name, **values):
    text = Path('templates', name+'.html').read_text()
    return re.sub('@@([a-z]+)@@', lambda m: values[m[1]], text)


def render(tag, sha, pages, licenses):
    out = OUT
    rev = subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
    if any(p.is_symlink() for p in Path("static").rglob("*")):
        raise ValueError("Unexpected asset symlink")
    shutil.copytree('static', out)
    base = dict(ICONS, repo=HOME, source=HOME+'/tree/'+rev,
                release=HOME+'/releases/tag/'+tag, tag=tag, install='cargo add ferris-auth@='+tag[1:])
    items = {s: article(s, pages[s], tag[1:]) for s in SLUGS}
    labels = {s: v[0] for s, v in items.items()}
    groups = {0: 'Getting started', 3: 'Identity', 7: 'Access control',
              10: 'Tokens and tools', 12: 'Limitations'}
    guides = ''.join(f'<a href="{url(s)}">{labels[s]}{ICONS["arrow"]}</a>' for s in SLUGS[3:12])
    module = out/'assets/ferris/ferris.js'
    digest = hashlib.sha256(module.read_bytes()).hexdigest()[:16]
    versioned = module.with_name(f'ferris.{digest}.js')
    shutil.copyfile(module, versioned)
    greeting = f'<script type="module" src="/assets/ferris/{versioned.name}"></script>'
    home = template('home', **base, guides=guides)
    (out/'index.html').write_text(template('frame', **base, title='Ferris Auth · Authentication for Rust',
                                           greeting=greeting, content=home))
    index = []
    for i, s in enumerate(SLUGS):
        title, text, body = items[s]
        index.append(dict(title=title, url=url(s), text=text))
        nav = ''
        for j, k in enumerate(SLUGS):
            if j in groups:
                nav += '<small>'+groups[j]+'</small>'
            current = ' aria-current="page"' if s == k else ''
            nav += f'<a href="{url(k)}"{current}>{labels[k]}</a>'
        def step(n):
            if not 0 <= n < len(SLUGS):
                return '<span></span>'
            k = SLUGS[n]
            name = ('← '+labels[k]) if n < i else (labels[k]+' →')
            return f'<a href="{url(k)}">{name}</a>'
        content = template('article', **base, heading=title, body=body, links=nav, path=path(s), file=HOME+'/blob/'+rev,
                           section=groups[max(j for j in groups if j <= i)], prev=step(i-1), next=step(i+1))
        folder = out/url(s).strip('/')
        folder.mkdir(parents=True, exist_ok=True)
        (folder/'index.html').write_text(template('frame', **base, title=title+' · Ferris Auth',
                                                   greeting='', content=content))
    (out/'search.json').write_text(json.dumps(index))
    (out/'licenses.txt').write_text(licenses)
    (out/'release.json').write_text(json.dumps(dict(tag=tag, sha=sha, main=rev)))
    print('Rendered', len(index), 'guides for', tag)


if __name__ == '__main__':
    tag, sha = release()
    render(tag, sha, *read_docs(lambda p: (Path("../..")/p).read_bytes()))
