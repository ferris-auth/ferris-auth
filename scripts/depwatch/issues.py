import json
import re
from .transport import SERVER, send


def client(repo, token):
    if not re.fullmatch('[a-z0-9_-]+/[a-z0-9_-]+', repo) or not token:
        raise ValueError('missing repo or token')
    endpoint = '/api/v1/repos/'+repo+'/issues'

    def request(page=0, payload=None):
        path = endpoint
        if payload is None:
            path += f'?state=all&type=issues&limit=50&page={page}'
        raw, headers = send(SERVER, path, {'Authorization':'token '+token,
                             'Content-Type':'application/json'}, payload)
        return json.loads(raw), headers
    return request


def existing(request):
    markers, ids = set(), set()
    for page in range(1, 201):
        data, headers = request(page)
        if not isinstance(data, list):
            raise ValueError('issue list')
        count = int(headers.get('x-total-count','-1'))
        for item in data:
            if item['number'] in ids:
                raise ValueError('unstable page')
            ids.add(item['number'])
            if not item.get('pull_request'):
                markers.update(re.findall(r'<!-- depwatch:v1:[0-9a-f]{64} -->', item['body'] or ''))
        if not data:
            if count > len(ids) or 'rel="next"' in headers.get('link',''):
                raise ValueError('incomplete issue list')
            return markers
        if len(ids) == count and 'rel="next"' not in headers.get('link',''):
            return markers
    raise ValueError('issue page limit')


def group(w, seen):
    fresh = sorted(w.items.keys() - seen, key=lambda m:w.items[m][0])
    if not fresh:
        return None
    lines = ['New dependency versions are available.', '']
    if w.config_url:
        lines.append(f'[Dependency configuration](<{w.config_url}>)\n')
    if w.notes:
        lines.append('Partial scan. Check the Actions log for skipped sources.\n')
    for m in fresh:
        label, current, best, link = w.items[m]
        link = link.replace("@", "%40")
        src = ', '.join(f'`{x}`' for x in sorted(w.locations.get(m, ())))
        lines.extend([f'- [{label}](<{link}>) {" / ".join(sorted(current))} → {best} ({src})', m])
    lines.extend(['', '- [ ] Review release notes and compatibility.',
                  '- [ ] Update pins and lockfiles in a reviewed change.',
                  '- [ ] Run the repository tests before merging.'])
    body = '\n'.join(lines).replace("@", "&#64;")
    if len(body.encode()) > 60000:
        raise ValueError('issue too large')
    return dict(title=f'Review dependency updates ({len(fresh)})', body=body)


def publish(w, request):
    if not w.items:
        return 0
    draft = group(w, existing(request))
    if not draft:
        return 0
    draft = group(w, existing(request))
    if not draft:
        return 0
    try:
        result, _ = request(payload=draft)
        return int(result['number'])
    except Exception:
        if group(w, existing(request)) is None:
            return -1
        raise
