import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const UI_COMPONENTS = path.join(ROOT, 'ui', 'src', 'components');
const SOURCE_DIRS = [
  path.join(ROOT, 'ui', 'src'),
  path.join(ROOT, 'crates'),
  path.join(ROOT, 'src-tauri', 'src'),
];

const violations = [];

function walk(dir, exts) {
  const out = [];
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...walk(full, exts));
    } else if (exts.some((ext) => entry.name.endsWith(ext))) {
      out.push(full);
    }
  }
  return out;
}

// 1. Ensure components use ONLY CSS token variables (no hardcoded hex/rgb/hsl colors or remote URLs)
for (const file of walk(UI_COMPONENTS, ['.svelte', '.css'])) {
  const content = fs.readFileSync(file, 'utf8');
  const styleMatch = content.match(/<style[^>]*>([\s\S]*?)<\/style>/);
  const css = styleMatch ? styleMatch[1] : file.endsWith('.css') ? content : '';
  const rel = path.relative(ROOT, file);

  if (/#[0-9a-fA-F]{3,8}\b/.test(css)) {
    violations.push(`[TOKEN] Hardcoded hex color in ${rel}`);
  }
  if (/\b(?:rgb|rgba|hsl|hsla)\s*\(/.test(css)) {
    violations.push(`[TOKEN] Hardcoded rgb/hsl color in ${rel}`);
  }
  if (/https?:\/\//i.test(css)) {
    violations.push(`[OFFLINE] Remote URL found in CSS of ${rel}`);
  }
}

// 2. Ensure zero remote font/style/script links in ui/index.html or ui/src
for (const file of walk(path.join(ROOT, 'ui', 'src'), ['.ts', '.svelte', '.css'])) {
  const content = fs.readFileSync(file, 'utf8');
  const rel = path.relative(ROOT, file);
  if (/fonts\.googleapis\.com|fonts\.gstatic\.com|cdn\.jsdelivr\.net|unpkg\.com/i.test(content)) {
    violations.push(`[OFFLINE] External CDN reference in ${rel}`);
  }
}

// 3. Ensure token files annotate every custom property with a measurement source
for (const tokenFile of [
  path.join(ROOT, 'ui', 'src', 'tokens', 'antigravity.tokens.css'),
  path.join(ROOT, 'ui', 'src', 'tokens', 'aistudio.tokens.css'),
]) {
  const lines = fs.readFileSync(tokenFile, 'utf8').split('\n');
  const rel = path.relative(ROOT, tokenFile);
  lines.forEach((line, idx) => {
    if (/^\s*--[a-z0-9-]+\s*:/.test(line) && !/\/\*\s*source:/i.test(line)) {
      violations.push(`[TOKEN_SOURCE] Missing source comment at ${rel}:${idx + 1}`);
    }
  });
}

// 4. Privacy check: ensure zero personal strings from user screenshots or uploaded backup exist anywhere in source
const forbiddenFragments = [
  'gursoymustaf',
  'Hey Erdem',
  'Gao Xianzhi',
  '40,622',
  'LGA775',
  'Q9550',
  'RX 570',
  'LibreOpus',
  'Relic Weight',
  'Tomb Digger',
  'PDF_Dosyasının_Eksiklik_Analizi',
];

for (const dir of SOURCE_DIRS) {
  for (const file of walk(dir, ['.rs', '.ts', '.svelte', '.css', '.json'])) {
    const content = fs.readFileSync(file, 'utf8');
    const rel = path.relative(ROOT, file);
    for (const frag of forbiddenFragments) {
      if (content.includes(frag)) {
        violations.push(`[PRIVACY] Forbidden screenshot/account string "${frag}" found in ${rel}`);
      }
    }
  }
}

if (violations.length > 0) {
  console.error('Verification failed:\n' + violations.map((v) => `  - ${v}`).join('\n'));
  process.exit(1);
}

console.log('PASS: All CSS token, offline-bundle, source-annotation, and privacy checks succeeded.');
