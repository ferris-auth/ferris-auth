export class Element extends EventTarget {
  constructor(tagName = 'DIV') {
    super();
    this.tagName = tagName;
    this.children = [];
    this.attrs = new Map();
    this.dataset = {};
    this.classList = {
      contains: name => name === 'open' && this.open,
      toggle: name => (this.open = !this.classList.contains(name)),
    };
  }
  set textContent(text) { this.text = text; this.children = []; }
  get textContent() { return this.text; }
  get firstElementChild() { return this.children[0]; }
  get childElementCount() { return this.children.length; }
  setAttribute(name, value) { this.attrs.set(name, String(value)); }
  getAttribute(name) { return this.attrs.get(name) ?? null; }
  append(element) { this.children.push(element); }
  replaceChildren(...elements) { this.children = elements; }
  querySelectorAll(selector) { return this.children.filter(el => el.tagName === selector); }
  click() { this.clicked = true; return this.onclick?.(); }
  focus() { this.focused = true; }
  select() { this.selected = true; }
  showModal() { this.open = true; }
  close() { this.open = false; }
}

export function page(globals = {}) {
  const elements = {};
  const document = Object.assign(new EventTarget(), {
    documentElement: new Element('HTML'),
    querySelector: selector => elements[selector],
    getElementById: id => elements['#' + id],
    querySelectorAll: selector => elements[selector] ?? [],
    createElement: tag => new Element(tag),
  });
  const window = new EventTarget();
  return { document, window, elements, browser: { document, window, ...globals } };
}

export function emit(target, type, fields) {
  target.dispatchEvent(Object.assign(new Event(type, { cancelable: true }), fields));
}
