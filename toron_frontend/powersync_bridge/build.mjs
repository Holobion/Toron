// Bundles the PowerSync bridge and copies the SDK worker (and its SQLite WASM) next to it,
// into ../assets/powersync, the folder the Dioxus app serves as an asset.
import { build } from 'esbuild';
import { cp, mkdir, rm } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const output = join(here, '..', 'assets', 'powersync');
const require = createRequire(import.meta.url);
const workerDirectory = dirname(require.resolve('@powersync/web/bundled_worker'));

await rm(output, { recursive: true, force: true });
await mkdir(output, { recursive: true });
await build({
  entryPoints: [join(here, 'src', 'bridge.js')],
  bundle: true,
  format: 'esm',
  minify: true,
  target: 'es2022',
  outfile: join(output, 'bridge.js'),
  logLevel: 'warning',
});
await cp(workerDirectory, join(output, 'worker'), {
  recursive: true,
  filter: (source) => !source.endsWith('.map'),
});
console.log(`PowerSync bridge written to ${output}`);
