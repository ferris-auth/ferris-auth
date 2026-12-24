import { body } from './body.mjs'
import { shell } from './shell.mjs'
import { hand,pose } from './hand.mjs'
const ease=x=>x<0?0:x>1?1:x*x*(3-2*x)
export function rig(p) {
 const f=(a,b)=>ease((p-a)/(b-a))
 const nod=Math.sin(Math.PI*f(.04,.69)), lift=f(.13,.76), smile=f(.41,.92)
 const t={
  lids:`translate(0 ${4*lift})`,
  squint:`translate(0 ${21*(1-smile)})`,
  jaw:`translate(0 ${-25*(1-smile)})`,
  chin:`translate(320 0) scale(${1-.99*smile} 1) translate(-320 0)`,
  shell:`translate(0 ${nod*6-3*lift})`,
  cap:`rotate(${-2*lift-2*nod} 320 110)`,
  claw:`rotate(${6*lift+3*nod} 488 258)`,
  brow:`translate(0 ${-10*nod-4*lift})`
 }
 for(const side of [1,-1]){
  const h=.49+.45*nod+.68*smile
  t[side===1?'left':'right']=`translate(0 ${182*(1-h)+4*(1-lift)+2*lift}) scale(1 ${h}) rotate(${side*(26-26*lift)} ${320-60*side} 182)`
 }
 pose(t,f(.15,.86),i=>i===4?f(.34,.93):f(.07+i*.042,.54+i*.053))
 return t
}
function defs(){
 const colors={rust:['#ff963d','#e74e17','#c83812'],face:['#9e2612','#e9541d','#b53611'],
   cheek:['#f4792b','#bc3815','#812411'],gold:['#ffdc8e','#d89a52','#af612b'],
   steel:['#55565c','#373943','#23252b']}
 return '<defs>'+Object.entries(colors).map(([id,c])=>
  `<linearGradient id="fa-${id}" x2="0" y2="1">${c.map((v,i)=>
    `<stop offset="${i/2}" stop-color="${v}"/>`).join('')}</linearGradient>`).join('')+'</defs>'
}
export function art(p,live=false){
 const values=rig(p)
 const t=k=>values[k]+(live?`" data-part="${k}`:'')
 return `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="520" viewBox="0 0 640 520" fill="none" stroke="#1d1b20" stroke-width="7" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
 ${defs()}${body(t)}${shell(t)}${hand(t)}</svg>`
}