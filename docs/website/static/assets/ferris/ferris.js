import { art, rig } from './art.mjs'

class Greeting extends HTMLElement {
  connectedCallback() {
    if (this.events) return
    const root = this.shadowRoot || this.attachShadow({mode:'open'})
    root.innerHTML = `<style>
      :host {display:block;width:min(100%,var(--ferris-size,32rem));aspect-ratio:16/13}
      button {display:block;appearance:none;border:0;width:100%;padding:0;
        background:none;cursor:pointer;touch-action:manipulation;
        color:inherit;border-radius:8%;-webkit-tap-highlight-color:transparent}
      button:focus-visible {outline:3px solid var(--ferris-focus,currentColor);outline-offset:2px}
      svg {display:block;width:100%;height:auto;pointer-events:none}
      @media(forced-colors:active){button{forced-color-adjust:none}}
    </style><button type="button" aria-pressed="false" aria-label="Keep Ferris smiling"
      aria-description="Hover for a preview. Press to toggle. Escape resets.">${art(0,true)}</button>`
    const button = root.querySelector('button')
    const parts = [...root.querySelectorAll('[data-part]')].map(el =>
      [el,el.hasAttribute('d')?'d':'transform',el.dataset.part])
    const motion = matchMedia('(prefers-reduced-motion: reduce)')
    let locked=false, hover=false, pos=0, target=0, raf=0, prev=0
    const paint = value => {
      pos=value
      const t=rig(pos)
      for (const [el,key,id] of parts) el.setAttribute(key,t[id])
    }
    const step = now => {
      const dt=Math.min(36,Math.max(0,now-prev))
      prev=now
      paint(target ? Math.min(1,pos+dt/580) : Math.max(0,pos-dt/485))
      raf=pos===target?0:requestAnimationFrame(step)
    }
    const update = () => {
      target=Number(locked || hover)
      button.setAttribute('aria-pressed',String(locked))
      if (motion.matches || target===pos) {
        cancelAnimationFrame(raf)
        raf=0
        paint(target)
      } else if (!raf) {
        prev=performance.now()
        raf=requestAnimationFrame(step)
      }
    }
    this.events=new AbortController()
    const {signal}=this.events
    const on=(el,name,fn)=>el.addEventListener(name,fn,{signal})
    const leave=()=>{hover=false;update()}
    on(button,'pointerenter',e=>{if(e.pointerType==='mouse'){hover=true;update()}})
    on(button,'pointerleave',leave)
    on(button,'pointercancel',leave)
    on(button,'click',()=>{locked=!locked;leave()})
    on(button,'keydown',e=>{if(e.key==='Escape'){locked=false;leave()}})
    on(window,'blur',leave)
    on(motion,'change',update)
    signal.addEventListener('abort',()=>cancelAnimationFrame(raf))
  }
  disconnectedCallback() {
    this.events?.abort()
    this.events=null
  }
}
if(!customElements.get('ferris-greeting'))customElements.define('ferris-greeting',Greeting)
