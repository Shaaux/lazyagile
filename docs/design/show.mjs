// node show.mjs '2Lm' 80x24    prints the screen after those keys, with <Enter>, <Escape>, <Tab> and <C-d> in brackets
// node show.mjs --chars        prints every special character the prototype uses, for cutting the fonts again
import fs from 'fs';
import vm from 'vm';

const source = fs.readFileSync(new URL('app.js', import.meta.url), 'utf8');
const context = vm.createContext({});
vm.runInContext(source + ';globalThis.app = { start, render, onKey, I }', context);
const { start, render, onKey, I: icons } = context.app;

const [keys = '', size = '120x34'] = process.argv.slice(2);
if (keys === '--chars') {
  const special = [...new Set(source + Object.values(icons).join(''))].filter((char) => char > '~');
  console.log(special.sort().join(''));
} else {
  const state = start();
  for (const key of keys.match(/<[^>]+>|./g) || []) {
    const name = key.length > 1 ? key.slice(1, -1) : key;
    const ctrl = name.startsWith('C-');
    onKey(state, ctrl ? name.slice(2) : name, ctrl);
  }
  console.log(render(state, ...size.split('x').map(Number)).text());
}
