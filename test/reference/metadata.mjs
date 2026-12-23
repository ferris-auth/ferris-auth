// Checked on unmasked synthetic responses only. Do not log values.
export function keyMetadata() {
  const starts = new Map()
  const invalid = () => { throw Error('Invalid synthetic key metadata') }
  return (path, data) => {
    const route = path.split('?')[0]
    if (route === '/api/auth/api-key/create') {
      const {key, start, prefix, id} = data
      if (!id || prefix !== null || typeof key !== 'string' ||
          !/^[a-zA-Z0-9_-]{64}$/.test(key) || start !== key.slice(0, 6)) invalid()
      starts.set(id, start)
    }
    if (route === '/api/auth/api-key/list') {
      for (const row of data.apiKeys) {
        if ('key' in row || row.prefix !== null ||
            !starts.has(row.id) || row.start !== starts.get(row.id)) invalid()
      }
    }
  }
}
