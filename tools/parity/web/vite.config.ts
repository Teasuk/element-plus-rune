import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vue from '@vitejs/plugin-vue';
import vueJsx from '@vitejs/plugin-vue-jsx';
import { defineConfig, type Plugin } from 'vite';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../../..');
const HARNESS_ANCHOR = path.resolve(__dirname, 'src/main.ts');

const VIRTUAL_DARK_ID = '\0ep-parity:composables/dark';
const VIRTUAL_LANG_ID = '\0ep-parity:composables/lang';
const VIRTUAL_ANCHOR_I18N_ID = '\0ep-parity:i18n/anchor';

const VIRTUAL_MODULES: Record<string, string> = {
  [VIRTUAL_DARK_ID]: `
import { ref } from 'vue';
const readDark = () =>
  typeof document !== 'undefined' &&
  document.documentElement.classList.contains('dark');
export const isDark = ref(readDark());
if (typeof MutationObserver !== 'undefined' && typeof document !== 'undefined') {
  const observer = new MutationObserver(() => {
    isDark.value = readDark();
  });
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['class'],
  });
}
export const toggleDark = () => {
  if (typeof document === 'undefined') return;
  document.documentElement.classList.toggle('dark');
  isDark.value = readDark();
};
`,
  [VIRTUAL_LANG_ID]: `
import { ref } from 'vue';
export const useLang = () => {
  const params =
    typeof window !== 'undefined'
      ? new URLSearchParams(window.location.search)
      : null;
  const raw = (params?.get('lang') ?? 'en-US').toLowerCase();
  return ref(raw.startsWith('zh') ? 'zh-CN' : 'en-US');
};
`,
  [VIRTUAL_ANCHOR_I18N_ID]: `
export default {
  'en-US': {
    'Basic Usage': 'Basic Usage',
    'basic-usage': 'basic-usage',
    'Horizontal Mode': 'Horizontal Mode',
    'horizontal-mode': 'horizontal-mode',
    'Scroll Container': 'Scroll Container',
    'scroll-container': 'scroll-container',
    'Anchor API': 'Anchor API',
    'anchor-api': 'anchor-api',
    'Anchor Attributes': 'Anchor Attributes',
    'anchor-attributes': 'anchor-attributes',
    'Anchor Events': 'Anchor Events',
    'anchor-events': 'anchor-events',
  },
  'zh-CN': {
    'Basic Usage': '基础用法',
    'basic-usage': 'basic-usage',
    'Horizontal Mode': '水平模式',
    'horizontal-mode': 'horizontal-mode',
    'Scroll Container': '滚动容器',
    'scroll-container': 'scroll-container',
    'Anchor API': 'Anchor API',
    'anchor-api': 'anchor-api',
    'Anchor Attributes': 'Anchor 属性',
    'anchor-attributes': 'anchor-attributes',
    'Anchor Events': 'Anchor 事件',
    'anchor-events': 'anchor-events',
  },
};
`,
};

/**
 * Resolves bare npm imports and trimmed docs helpers inside
 * `.ref/element-plus/docs/examples/<component>/<id>.vue` against this
 * harness's node_modules and lightweight virtual stubs.
 */
function resolveRefDemosPlugin(): Plugin {
  return {
    name: 'resolve-ep-ref-demos',
    enforce: 'pre',
    async resolveId(source, importer, options) {
      if (source in VIRTUAL_MODULES) {
        return source;
      }
      if (!importer) return null;
      const normalized = importer.replace(/\\/g, '/');
      if (!normalized.includes('/.ref/element-plus/')) return null;

      if (source === '~/composables/dark') {
        return VIRTUAL_DARK_ID;
      }
      if (source === '~/composables/lang') {
        return VIRTUAL_LANG_ID;
      }
      if (source.endsWith('.vitepress/i18n/component/anchor.json')) {
        return VIRTUAL_ANCHOR_I18N_ID;
      }
      if (
        !source.startsWith('.') &&
        !source.startsWith('/') &&
        !source.startsWith('\0') &&
        !source.startsWith('~')
      ) {
        const resolved = await this.resolve(source, HARNESS_ANCHOR, {
          ...options,
          skipSelf: true,
        });
        if (resolved) return resolved;
      }
      return null;
    },
    load(id) {
      return VIRTUAL_MODULES[id] ?? null;
    },
  };
}

export default defineConfig({
  publicDir: path.resolve(REPO_ROOT, '.ref/element-plus/docs/public'),
  plugins: [resolveRefDemosPlugin(), vue(), vueJsx()],
  resolve: {
    alias: {
      vue: path.resolve(__dirname, 'node_modules/vue'),
      'element-plus': path.resolve(__dirname, 'node_modules/element-plus'),
      '@element-plus/icons-vue': path.resolve(
        __dirname,
        'node_modules/@element-plus/icons-vue',
      ),
    },
  },
  server: {
    fs: {
      allow: [REPO_ROOT],
    },
  },
  optimizeDeps: {
    include: [
      'vue',
      'element-plus',
      '@element-plus/icons-vue',
      'dayjs',
      '@vueuse/core',
    ],
  },
  build: {
    target: 'esnext',
  },
});
