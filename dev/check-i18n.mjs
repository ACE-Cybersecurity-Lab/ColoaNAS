// Checks the translations in frontend/i18n.js against the strings in use. No packages needed.
//   node dev/check-i18n.mjs
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const read = (p) => readFileSync(fileURLToPath(new URL(`../${p}`, import.meta.url)), 'utf8');
const I18N = new Function('navigator', 'localStorage', `${read('frontend/i18n.js')}\nreturn I18N;`)({ languages: ['vi'] }, { getItem: () => null });

const VIETNAMESE = /[À-ÃÈ-ÊÌÍÒ-ÕÙÚÝà-ãè-êìíò-õùúýĂăĐđĨĩŨũƠơƯưẠ-ỹ]/;
const problems = [];
const holes = (s) => [...new Set([...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]))].sort().join();
const used = new Map(); // dictionary key -> { text, where }
const use = (key, text, where) => {
  const seen = used.get(key);
  if (seen && seen.text !== text) problems.push(`${where}: ${key} has another text in ${seen.where}`);
  else if (!seen) used.set(key, { text, where });
};

// UI strings: t('…') in app.js, [data-i18n] in index.html, service names from the daemon.
const app = read('frontend/app.js').replace(/^\s*\/\/.*$/gm, '').replace(/\/\*[\s\S]*?\*\//g, '');
const call = /(?<![\w.])t\('((?:[^'\\]|\\.)*)'/g;
for (const m of app.matchAll(call)) use(m[1].replace(/\\(.)/g, '$1'), m[1].replace(/\\(.)/g, '$1'), 'app.js');
app.replace(call, 't(').split('\n').forEach((line) => {
  if (VIETNAMESE.test(line)) problems.push(`app.js: Vietnamese text outside t(): ${line.trim().slice(0, 120)}`);
});
for (const m of read('frontend/index.html').matchAll(/data-i18n(?: aria-label="([^"]*)")?[^>]*>([^<]*)/g)) {
  for (const s of [m[1], m[2].trim()]) if (s) use(s, s, 'index.html');
}
for (const m of read('core/src/system.rs').matchAll(/name: "([^"]*)"/g)) if (VIETNAMESE.test(m[1])) use(m[1], m[1], 'system.rs');

// Daemon messages: msg!("code", "text", name = …), and their copies in the mock server.
const literal = (s) => s.replace(/\\(.)/g, '$1');
for (const f of readdirSync(fileURLToPath(new URL('../core/src', import.meta.url)))) {
  if (f === 'i18n.rs') continue; // its own documentation and tests
  const src = read(`core/src/${f}`).replace(/^\s*\/\/.*$/gm, '');
  for (const m of src.matchAll(/msg!\(\s*"([^"]+)",\s*"((?:[^"\\]|\\.)*)"/g)) {
    use(`@${m[1]}`, literal(m[2]), f);
    let end = m.index + m[0].length;
    for (let depth = 1; depth; end++) depth += { '(': 1, ')': -1 }[src[end]] || 0;
    const given = [...src.slice(m.index + m[0].length, end).matchAll(/,\s*(\w+) = /g)].map((x) => x[1]).sort().join();
    if (given !== holes(m[2])) problems.push(`${f}: ${m[1]} is given (${given}) but its text uses (${holes(m[2])})`);
  }
}
const mock = read('dev/mock-server.mjs');
for (const m of mock.matchAll(/(?:bad\(res, |msg\('\w+', )'([\w.]+)', (['"])(.*?)\2/g)) use(`@${m[1]}`, literal(m[3]), 'mock-server.mjs');
for (const m of mock.matchAll(/alert\('\w+', '\w+', '([\w.]+)', '([^']*)', '([^']*)'/g)) {
  use(`@${m[1]}`, m[2], 'mock-server.mjs');
  use(`@${m[1]}.detail`, m[3], 'mock-server.mjs');
}

for (const [lang, dict] of Object.entries(I18N.dict)) {
  if (lang === 'vi') continue; // the source language
  for (const [key, { text, where }] of used) {
    if (!Object.hasOwn(dict, key)) { problems.push(`${lang}: missing "${key}" (${where})`); continue; }
    for (const v of [dict[key]].flat()) {
      if (holes(v) !== holes(text)) problems.push(`${lang}: "${key}" has different {placeholders}`);
      if (VIETNAMESE.test(v)) problems.push(`${lang}: "${key}" is still Vietnamese`);
    }
  }
  for (const key of Object.keys(dict)) if (!used.has(key)) problems.push(`${lang}: unused "${key}"`);
}

console.log(problems.length ? problems.join('\n') : `i18n: ${used.size} strings, all translated`);
process.exit(problems.length ? 1 : 0);
