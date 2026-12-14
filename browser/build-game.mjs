import { execFileSync } from 'node:child_process';
import { copyFileSync } from 'node:fs';

// Ask Cargo for the artifact path so a custom target directory works too.
const build = execFileSync('cargo', [
  'build', '--lib', '--release', '--locked', '--target', 'wasm32-unknown-unknown',
  '--message-format=json-render-diagnostics',
], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
const artifact = build.trim().split('\n').map(line => JSON.parse(line))
  .find(entry => entry.reason === 'compiler-artifact' && entry.target.name === 'no_survivors');
copyFileSync(artifact.filenames.find(path => path.endsWith('.wasm')), 'public/game.wasm');
