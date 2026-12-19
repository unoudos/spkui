// Compila spk (el de spork-basic) a wasm y lo deja en los assets de la app. Ejecútalo cuando cambie el lenguaje.
//   rustup target add wasm32-wasip1        (una sola vez)
//   cd tools && node make-spk.mjs [ruta a spork-basic]
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const sb = path.resolve(here, process.argv[2] || '../../../spork-basic');
const dst = path.resolve(here, '../app/src/main/assets/spork/spk.wasm');
// sin la pila grande, un programa muy anidado rompe el compilador dentro del wasm
execFileSync('cargo', ['build', '--release', '--no-default-features', '--target', 'wasm32-wasip1'],
  { cwd: sb, stdio: 'inherit', env: { ...process.env, RUSTFLAGS: '-C link-arg=-zstack-size=16777216' } });
fs.copyFileSync(path.join(sb, 'target/wasm32-wasip1/release/spk.wasm'), dst);
console.log(`spk.wasm: ${(fs.statSync(dst).size / 1048576).toFixed(1)} MB`);
