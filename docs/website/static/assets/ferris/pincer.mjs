// The moving jaw closes around its hinge before the whole claw settles upright.
export function pose(t,lift,close) {
  const dip=Math.sin(Math.PI*lift)
  t.wrist=`translate(${12*lift} ${12*dip-7*lift}) rotate(${18*lift-5*dip} 96 225)`
  t.pinch=`rotate(${-43*close} 103 202)`
}

export const pincer = t => `
<path fill="url(#fa-steel)" d="M48 228 135 216 148 279 119 307 71 300 46 275Z"/>
<path fill="url(#fa-cheek)" d="M44 233Q86 269 140 230L144 262Q104 307 46 264Z"/>
<g transform="${t('wrist')}">
 <g transform="${t('pinch')}">
  <path fill="url(#fa-cheek)" d="M86 214 87 165 110 144 115 151Q149 133 155 88 192 152 143 213L117 236Z"/>
  <path stroke="none" fill="#f06b25" d="M156 100Q176 145 145 192L122 175Q158 146 156 100"/>
  <path stroke="#ffad59" stroke-width="4" d="M158 116Q161 145 144 165"/>
 </g>
 <path fill="url(#fa-rust)" d="M45 52Q-6 110 17 205L49 247 100 267 143 244 154 199 123 169 91 161 77 123 64 124Q45 99 45 52Z"/>
 <path fill="#a73616" stroke="none" d="M49 104 66 151 100 184 123 182 148 200 137 238 101 260 57 243 102 226 111 202 58 166Z"/>
 <path stroke="none" fill="#ff8132" d="M40 77 33 135 52 179 26 198Q7 134 40 77"/>
 <path stroke="#ffad59" stroke-width="5" d="M33 91Q10 148 25 201L53 239"/>
 <path stroke="#7e2d18" stroke-width="5" d="M103 228 116 202 136 189"/>
</g>`
