// Keep frozen fixture output in code-unit order across locales.
export function compareFields(left,right) {
  if(left===right)return 0
  return left<right?-1:1
}
