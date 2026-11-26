// markrush's src/md is a port of spider-paint's src/md: this compares the two on the same files.
//   node tests/parity.mjs [path/to/spider-paint] [files…]     (default: ../spider-paint and its markdown and code)
// For each file: the HTML (md-rush --html, the code colours included) and the terminal lines (md-rush -v --width 72
// --no-images) must be the same as spider-paint's toHtml / mdToTerminal give.
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, resolve, extname } from 'node:path';
import { pathToFileURL } from 'node:url';

const args = process.argv.slice(2);
const spider = resolve(args[0] ?? '../spider-paint');
const { parse, toHtml, codeHtml } = await import(pathToFileURL(join(spider, 'src/md/markdown.js')));
const { mdToTerminal } = await import(pathToFileURL(join(spider, 'bin/spider-md.mjs')));
const bin = resolve('target/release/md-rush');
const LANG = { '.js': 'js', '.mjs': 'js', '.html': 'html', '.css': 'css', '.json': 'json', '.sh': 'sh', '.rs': 'rust', '.py': 'python' };

const walk = (dir, depth = 0) =>
  readdirSync(dir).flatMap((n) => {
    if (n.startsWith('.') || n === 'node_modules' || n === 'target') return [];
    const p = join(dir, n);
    const st = statSync(p);
    if (st.isDirectory()) return depth < 2 ? walk(p, depth + 1) : [];
    return (extname(n) === '.md' || LANG[extname(n)]) && st.size < 400_000 ? [p] : [];
  });
const files = args.length > 1 ? args.slice(1) : [...walk(spider), ...walk(resolve('src'))];
let bad = 0;
const first = (a, b) => {
  let k = 0;
  while (k < a.length && a[k] === b[k]) k++;
  return `at ${k}:\n  js:   ${JSON.stringify(a.slice(Math.max(0, k - 60), k + 60))}\n  rust: ${JSON.stringify(b.slice(Math.max(0, k - 60), k + 60))}`;
};
for (const f of files) {
  const text = readFileSync(f, 'utf8');
  const lang = LANG[extname(f)];
  const html = lang ? `<pre data-lang="${lang}"><code>${codeHtml(text, lang)}</code></pre>` : toHtml(parse(text));
  const rhtml = execFileSync(bin, ['--html', f], { encoding: 'utf8', maxBuffer: 1 << 28 });
  if (html !== rhtml) (bad++, console.log(`HTML  ${f} ${first(html, rhtml)}`));
  const term = mdToTerminal(text, { file: f, width: 72 });
  const rterm = execFileSync(bin, ['-v', f, '--width', '72', '--no-images'], { encoding: 'utf8', maxBuffer: 1 << 28 }).replace(/\n$/, '');
  if (term !== rterm) (bad++, console.log(`TERM  ${f} ${first(term, rterm)}`));
}
console.log(`${files.length} files, ${bad ? `${bad} differences` : 'the same'}`);
process.exitCode = bad ? 1 : 0;
