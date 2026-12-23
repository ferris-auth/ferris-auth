"""Read bounded public JSON, and keep the local issue endpoint separate."""
import http.client
import json
import re
import time
from urllib.parse import urlsplit

SERVER = 'privatedevelopment.xyz'
UA = 'DependencyReview/1.0 (+https://privatedevelopment.xyz)'
BUILTINS = {'registry.npmjs.org', 'index.crates.io', 'api.github.com'}
LIMIT = 16 * 1024 * 1024


def public_url(url, hosts):
    u = urlsplit(url)
    if (u.scheme != 'https' or u.netloc not in hosts or u.netloc == SERVER or
            not re.fullmatch(r'[a-z0-9][a-z0-9.-]*\.[a-z]{2,}', u.netloc)
            or not u.path.startswith('/') or u.path.startswith('//') or u.fragment
            or any(ord(c) <= 32 or c in '<>\\' for c in url)):
        raise ValueError('unapproved URL')
    return u.netloc, u.path + ('?' + u.query if u.query else '')


def send(host, path, headers, payload=None):
    method = 'GET' if payload is None else 'POST'
    data = None if payload is None else json.dumps(payload).encode()
    for attempt in range(3):
        conn = http.client.HTTPSConnection(host, timeout=20)
        try:
            conn.request(method, path, data, {'User-Agent': UA, **headers})
            r = conn.getresponse()
            body = r.read(LIMIT + 1)
            if len(body) > LIMIT:
                raise ValueError('response too large')
            if r.status == (200 if data is None else 201):
                return body, {k.lower(): v for k, v in r.getheaders()}
            if r.status not in (429, 500, 502, 503, 504) or data is not None:
                raise RuntimeError('HTTP ' + str(r.status))
            wait = int(r.getheader('Retry-After', 2**attempt))
            if not 0 <= wait <= 10:
                raise RuntimeError('rate limited')
        except (OSError, http.client.HTTPException):
            if data is not None:
                raise
            wait = 2**attempt
        finally:
            conn.close()
        if attempt < 2:
            time.sleep(wait)
    raise RuntimeError('GET exhausted')


def fetch(url, hosts, lines=False):
    host, path = public_url(url, hosts)
    accept = ('application/vnd.npm.install-v1+json' if host == 'registry.npmjs.org'
              else 'application/json')
    body, headers = send(host, path, {'Accept': accept})
    if lines:
        return [json.loads(x) for x in body.splitlines()], headers
    return json.loads(body), headers
