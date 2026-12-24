const rad = Math.PI / 180
const rot = (x,y,a) => [x*Math.cos(a)-y*Math.sin(a),x*Math.sin(a)+y*Math.cos(a)]
function joint(t,key,x,y,angle,length,r) {
 const p=rot(0,-length,angle*rad)
 const d=`M${x.toFixed(2)} ${y.toFixed(2)}l${p[0].toFixed(2)} ${p[1].toFixed(2)}`
 t[key]=d
 return [x+p[0],y+p[1]]
}
export function pose(t,e,u) {
 t.wrist=`translate(${88+14*e} ${218+12*e-13*Math.sin(e*Math.PI)}) rotate(${-82*e})`
 for(let i=0;i<4;i++){
  const curl=u(i)
  const length=[.76,.94,1,.92][i]
  let x=-39+i*26,y=-36-[0,7,10,6][i]
  for(let j=0;j<3;j++){
   const arc=[82,154,225][j]*rad*curl
   const reach=length*[34,28,27][j]*Math.cos(arc)
   const tilt=(i-1.6)*2*(1-curl)
   ;[x,y]=joint(t,'f'+i+j,x,y,tilt,reach)
  }
 }
 const lift=u(4)
 const [x,y]=joint(t,'thumb',33,17,52+42*lift+15*Math.sin(Math.PI*lift),37)
 joint(t,'tip',x,y,36+43*lift,33)
}
export function hand(t) {
 function bone(k,r=10) {
  const d=`d="${t(k)}"`
  return `<path ${d} stroke-width="${r*2+6}"/><path ${d} stroke="#545159" stroke-width="${r*2}"/>
  <path ${d} stroke="#36353a" stroke-width="${r*1.47}" transform="translate(1 1)"/>`
 }
 let fingers=''
 for(let i=0;i<4;i++){
  for(let j=0;j<3;j++)fingers+=bone('f'+i+j)
 }
 return `
 <path fill="#252732" d="M65 180Q34 210 50 285 75 311 125 289L136 221Z"/>
 <path fill="url(#fa-cheek)" d="M43 247Q89 272 130 244L135 275Q100 314 45 277Z"/>
 <g transform="${t('wrist')}" stroke-width="6">
  <rect x="-51" y="-48" rx="23" width="103" height="102" fill="#3c3739"/>
  <path d="M-51-22-25-46 33-46 16 10 14 42H-25L-50 19Z" fill="url(#fa-rust)"/>
  <path stroke="#ff9f52" stroke-width="3" d="M-46-20-23-40 22-40"/>
  ${fingers}
  ${bone('thumb',14)}${bone('tip',13)}
 </g>`
}
