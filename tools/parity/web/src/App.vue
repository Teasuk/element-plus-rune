<script setup lang="ts">
import {
  computed,
  nextTick,
  onMounted,
  ref,
  shallowRef,
  watchEffect,
  type Component,
} from 'vue';
import { ElConfigProvider } from 'element-plus';
import en from 'element-plus/es/locale/lang/en';
import zhCn from 'element-plus/es/locale/lang/zh-cn';
import { listDemos, loadDemo } from './demoRegistry';

declare global {
  interface Window {
    __PARITY_READY__?: boolean;
    __PARITY_ERROR__?: string;
    __PARITY_DEMOS__?: string[];
  }
}

type EpSize = 'large' | 'default' | 'small';

const params = new URLSearchParams(window.location.search);
const demoKey = params.get('demo') ?? 'button/basic';
const darkParam = params.get('dark');
const isDark = ref(darkParam === '1' || darkParam === 'true');
const langParam = (params.get('lang') ?? 'en').toLowerCase();
const sizeParam = params.get('size');

const locale = computed(() => (langParam.startsWith('zh') ? zhCn : en));
const componentSize = computed<EpSize | undefined>(() => {
  if (sizeParam === 'large' || sizeParam === 'default' || sizeParam === 'small') {
    return sizeParam;
  }
  return undefined;
});

const activeDemo = shallowRef<Component | null>(null);
const errorMessage = ref<string | null>(null);

watchEffect(() => {
  const root = document.documentElement;
  root.classList.toggle('dark', isDark.value);
  root.style.colorScheme = isDark.value ? 'dark' : 'light';
});

function waitForPaint(): Promise<void> {
  return new Promise((resolve) => {
    requestAnimationFrame(() => {
      requestAnimationFrame(() => resolve());
    });
  });
}

onMounted(async () => {
  window.__PARITY_READY__ = false;
  window.__PARITY_ERROR__ = undefined;
  window.__PARITY_DEMOS__ = listDemos();

  try {
    const demoComponent = await loadDemo(demoKey);
    activeDemo.value = demoComponent;
    await nextTick();
    if (document.fonts?.ready) {
      await document.fonts.ready;
    }
    await waitForPaint();
  } catch (err) {
    const message =
      err instanceof Error ? (err.stack ?? err.message) : String(err);
    errorMessage.value = message;
    window.__PARITY_ERROR__ = message;
    await nextTick();
  } finally {
    window.__PARITY_READY__ = true;
  }
});
</script>

<template>
  <ElConfigProvider :locale="locale" :size="componentSize">
    <main id="parity-root" :data-demo="demoKey" :data-dark="isDark ? '1' : '0'">
      <pre v-if="errorMessage" class="parity-error">{{ errorMessage }}</pre>
      <component :is="activeDemo" v-else-if="activeDemo" />
    </main>
  </ElConfigProvider>
</template>
