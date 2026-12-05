import { existsSync, lstatSync, readdirSync, readFileSync, utimesSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { defineConfig, type Plugin } from 'vite';

// Cargo tracks the mtimes of individual files embedded by Tauri. Vite recreates
// dist on each build, including public assets, even when their bytes are identical.
function preserveEmbeddedAssetTimes(): Plugin {
  let outDir: string;
  const previous = new Map<string, { bytes: Buffer; mtime: number }>();
  return {
    name: 'preserve-embedded-asset-times',
    apply: 'build',
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
    },
    buildStart() {
      previous.clear();
      if (!existsSync(outDir)) return;
      for (const entry of readdirSync(outDir, { recursive: true, withFileTypes: true })) {
        if (!entry.isFile()) continue;
        const path = join(entry.parentPath, entry.name);
        previous.set(path, { bytes: readFileSync(path), mtime: lstatSync(path).mtimeMs / 1000 });
      }
    },
    writeBundle() {
      for (const [path, { bytes, mtime }] of previous) {
        const stat = lstatSync(path, { throwIfNoEntry: false });
        if (stat?.isFile() && stat.size === bytes.length && readFileSync(path).equals(bytes))
          utimesSync(path, stat.atime, mtime);
      }
      previous.clear();
    },
  };
}

export default defineConfig({
  plugins: [preserveEmbeddedAssetTimes()],
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    proxy: { '/bridge': 'http://127.0.0.1:3838' },
  },
  build: {
    target: 'es2022',
    rollupOptions: {
      input: {
        main: 'index.html',
        library: 'symbol-library.html',
        templates: 'template-library.html',
        cables: 'cable-library.html',
        manufacturers: 'manufacturer-library.html',
        mapping: 'symbol-part-mapping.html',
      },
    },
  },
});
