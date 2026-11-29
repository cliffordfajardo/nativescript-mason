import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const PKG_DIR = resolve(__dirname);
const ENTRY_FILES = ['index.ios.ts', 'index.android.ts', 'index.windows.ts', 'index.linux.ts'] as const;

describe('repro: root entry points export MasonList as Ul/Ol, shadowing web.ts BlockElement Ul/Ol', () => {
  it('web.ts defines semantic Ul and Ol extending BlockElement', () => {
    const webSrc = readFileSync(resolve(PKG_DIR, 'web.ts'), 'utf8');
    expect(webSrc).toMatch(/export class Ul extends BlockElement/);
    expect(webSrc).toMatch(/export class Ol extends BlockElement/);
  });

  it.fails('platform root entry points should not shadow web.ts Ul/Ol with ./list OrderedList/UnorderedList', () => {
    for (const file of ENTRY_FILES) {
      const src = readFileSync(resolve(PKG_DIR, file), 'utf8');
      expect(src, `${file} re-exports ./list as Ol/Ul before export * from './web'`).not.toMatch(
        /export\s*\{\s*OrderedList\s+as\s+Ol,\s*UnorderedList\s+as\s+Ul\s*\}\s*from\s*['"]\.\/list['"]/,
      );
    }
  });

  it.fails('list/index.ios.ts _addViewToNativeVisualTree should not silently no-op dynamically inserted children', () => {
    const iosListSrc = readFileSync(resolve(PKG_DIR, 'list/index.ios.ts'), 'utf8');
    expect(iosListSrc).not.toMatch(/public\s+_addViewToNativeVisualTree\s*\([^)]*\)\s*:\s*boolean\s*\{\s*return\s+true;\s*\}/);
  });
});
