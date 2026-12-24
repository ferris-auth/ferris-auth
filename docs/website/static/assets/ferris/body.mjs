function legs() {
 return `
 <path fill="#643121" d="M236 322 104 296 66 326 110 333 232 371ZM213 338 133 323 111 358 208 385ZM254 366 198 350 175 388 230 398Z"/>
 <path fill="url(#fa-steel)" d="m110 297-28 42-43 26-14-14 53-53ZM143 323l-10 42-34 28-23-14 39-56ZM209 352l-4 31-26 32-25-10 29-53Z"/>
 <path fill="url(#fa-cheek)" d="M27 352 7 469 52 379 46 356ZM77 378 64 507 107 414 99 380ZM153 402l32 85 1-65-9-21Z"/>
 <path stroke="#d09b65" stroke-width="4" d="m35 343 43-40m8 68 29-41m46 64 24-34"/>
 <path fill="#352720" stroke="none" d="m34 393-22 65 8-55Zm53 33-20 73 5-73Zm79 14 17 38-1-38Z"/>`
}
export const body = t => `
<g stroke-width="7">${legs()}<g transform="translate(640 0) scale(-1 1)">${legs()}</g></g>
<path fill="#29252a" d="M185 328 271 408H369L455 328Z"/>
<path fill="#68422d" stroke-width="4" d="M253 377H387L368 394H272Z"/>
<path fill="url(#fa-steel)" d="M158 207Q320 246 482 207L470 342 402 372H238L170 342Z"/>
<g fill="#20232b" stroke-width="5">
 <path d="m194 287 88 17v57l-72-12-16-19Z M446 287l-88 17v57l72-12 16-19Z"/>
 <path fill="#45474b" d="M191 282 283 300 274 320 200 306ZM449 282 357 300 366 320 440 306Z"/>
 <path fill="#535356" d="M181 210 313 266 292 298 266 278 207 288ZM459 210 327 266 348 298 374 278 433 288Z"/>
 <path fill="#252830" d="M295 275H345V369H295Z"/>
 <path fill="url(#fa-gold)" d="M302 312H338V336H302Z"/>
</g>
<g transform="${t('claw')}">
 <circle cx="493" cy="281" r="61" fill="#2a2526"/>
 <path fill="url(#fa-cheek)" d="M466 254 541 202 589 207 627 258Q636 358 427 403L523 331 540 285Z"/>
 <path fill="url(#fa-rust)" d="M620 262 579 239 516 326 493 312Q433 324 413 381 406 287 465 250L550 211 588 216Z"/>
 <path stroke="none" fill="#ae3b19" d="M420 350 448 306 514 274 537 293 516 320 493 305Q442 316 420 350"/>
 <path stroke="#ffa255" stroke-width="5" d="m432 303 34-49 83-38 33 5m-57 113-78 60"/>
</g>
<path fill="#313037" d="M189 228Q126 203 66 265L59 300Q118 346 178 308Z"/>
<path fill="url(#fa-cheek)" d="m140 225 22 89-25 4-25-83Z"/>
`
