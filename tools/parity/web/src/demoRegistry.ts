import type { Component } from 'vue';

export type DemoLoader = () => Promise<{ default: Component }>;

/**
 * Relative path from `tools/parity/web/src/demoRegistry.ts` to the repo-root
 * `.ref/element-plus/docs/examples/` directory (4 levels up).
 */
const EXAMPLE_MARKER = '/.ref/element-plus/docs/examples/';

const rawModules = import.meta.glob<{ default: Component }>(
  '../../../../.ref/element-plus/docs/examples/*/*.vue',
  { eager: false },
);

const registry = new Map<string, DemoLoader>();

for (const [rawPath, loader] of Object.entries(rawModules)) {
  const normalized = rawPath.replace(/\\/g, '/');
  const markerIndex = normalized.indexOf(EXAMPLE_MARKER);
  if (markerIndex === -1) continue;
  const rel = normalized.slice(markerIndex + EXAMPLE_MARKER.length);
  const key = rel.replace(/\.vue$/i, '');
  registry.set(key, loader);
}

const sortedKeys = Array.from(registry.keys()).sort((a, b) =>
  a.localeCompare(b),
);

function normalizeKey(key: string): string {
  return key
    .trim()
    .replace(/\\/g, '/')
    .replace(/^\/+/, '')
    .replace(/\.vue$/i, '');
}

/** Lists all discovered official Element Plus demo keys (`<component>/<id>`). */
export function listDemos(): string[] {
  return [...sortedKeys];
}

/** Returns whether a demo key exists in the discovered registry. */
export function hasDemo(key: string): boolean {
  return registry.has(normalizeKey(key));
}

/** Dynamically loads an official Element Plus `.vue` demo by `<component>/<id>`. */
export async function loadDemo(key: string): Promise<Component> {
  const normalized = normalizeKey(key);
  const loader = registry.get(normalized);
  if (!loader) {
    throw new Error(`Official Element Plus demo not found: ${normalized}`);
  }
  const mod = await loader();
  if (!mod?.default) {
    throw new Error(`Official Element Plus demo has no default export: ${normalized}`);
  }
  return mod.default;
}
