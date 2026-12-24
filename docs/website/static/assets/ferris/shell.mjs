export const shell = t => `
<g transform="${t('shell')}">
<path fill="#802d19" d="M107 182 186 120 320 98 454 120 534 182 466 233 368 272H272L174 233Z"/>
<path stroke="none" fill="url(#fa-cheek)" d="M113 182 177 173 223 201 273 260 187 227Z M527 182 463 173 417 201 367 260 453 227Z"/>
<path fill="url(#fa-face)" stroke="none" d="M178 151H462L410 199 439 232 367 267H273L201 232 230 199Z"/>
<path fill="#271c1a" stroke="#932f15" stroke-width="4" d="M176 155H464L409 204H231Z"/>
<clipPath id="fa-eyes">
 <path d="M225 161H291V191H243ZM415 161H349V191H397Z" transform="${t('lids')}"/>
</clipPath>
<g stroke="none" fill="#fff4c5" clip-path="url(#fa-eyes)">
 <path transform="${t('left')}" d="M230 190 Q256 146 289 190V207H230Z"/>
 <path transform="${t('right')}" d="M410 190 Q384 146 351 190V207H410Z"/>
 <path fill="#271c1a" transform="${t('squint')}" d="M225 216V203Q259 163 293 203V216ZM347 216V203Q381 163 415 203V216Z"/>
</g>
<g transform="${t('brow')}" stroke="none">
 <path fill="#9c3517" d="M107 182 177 145 320 173 463 145 533 182 453 160 320 193 187 160Z"/>
 <path fill="url(#fa-rust)" d="M108 181 193 119 320 98 447 119 532 181 455 155 320 184 185 155Z"/>
 <path fill="#ffad59" d="M118 175 184 150 320 180 456 150 522 175 455 155 320 184 185 155Z"/>
 <path fill="#ffbd70" opacity=".65" d="M130 167 195 120 229 115 194 126ZM418 126 446 125 487 155Z"/>
</g>
<path stroke="#ec6728" stroke-width="3" d="m216 218 15-13h176l13 13"/>
<clipPath id="fa-jaw">
 <path d="M251 211 Q320 243 389 211V259H251Z"/>
</clipPath>
<g clip-path="url(#fa-jaw)" stroke="none">
 <g transform="${t('jaw')}">
  <path fill="#331b1b" d="M251 202V208Q320 294 389 208V202Z"/>
  <path fill="#ffefc9" d="M269 203V217Q320 254 371 217V203Z"/>
 </g>
</g>
<path stroke="#381e18" stroke-width="5" transform="${t('chin')}" d="M287 229H353"/>
<g transform="${t('cap')}">
 <path fill="url(#fa-steel)" d="M211 113 177 83 219 42 320 9 421 42 463 83 429 113Z"/>
 <path stroke="none" fill="#1c2029" d="m184 83 36-35 29 44-34 17ZM456 83l-36-35-29 44 34 17Z"/>
 <path stroke="#787672" stroke-width="3" d="M211 57 222 46 320 15 410 44"/>
 <path stroke="#8c8378" stroke-width="2" d="m226 52 13-5m-8 8 5-2m159 7 4 5m-7-3 2 3"/>
 <path fill="#23262e" d="M211 115V94Q320 56 429 94V115Q320 156 211 115Z"/>
 <path stroke="#776452" stroke-width="3" d="M218 115Q320 146 422 115"/>
 <path fill="url(#fa-gold)" stroke-width="4" d="M210 113V101Q320 65 430 101V113Q320 81 210 113Z"/>
 <g transform="translate(320 56)">
  <path fill="url(#fa-gold)" stroke-width="4" d="M-27-16Q-10-18 0-25 10-18 27-16Q28 17 0 31-28 17-27-16Z"/>
  <circle cy="-3" r="8" fill="#201d1c" stroke="none"/>
  <path fill="#201d1c" stroke="none" d="M0-7 7 16H-7Z"/>
 </g>
</g></g>`
