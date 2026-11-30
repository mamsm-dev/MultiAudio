<script setup lang="ts">
const { t, toggle: toggleLang } = useLang()
const { dark, toggle: toggleTheme } = useTheme()
const base = useRuntimeConfig().app.baseURL

const button = 'flex h-10 min-w-10 items-center justify-center rounded-xl border border-neutral-200 px-3 text-sm hover:border-primary dark:border-neutral-800'
</script>

<template>
  <header class="sticky top-0 z-10 border-b border-neutral-200 bg-white/90 backdrop-blur dark:border-neutral-800 dark:bg-neutral-950/90">
    <div class="mx-auto flex max-w-6xl items-center gap-2 px-4 py-3">
      <a href="#top" class="me-auto flex items-center gap-2 text-lg font-bold">
        <img :src="`${base}favicon.svg`" alt="" width="32" height="32">
        <bdi class="hidden min-[420px]:inline">MultiAudio</bdi>
      </a>
      <a href="#features" class="hidden px-3 text-sm sm:block">{{ t.features }}</a>
      <a href="#how" class="hidden px-3 text-sm sm:block">{{ t.how }}</a>
      <a href="#download" class="px-2 text-sm">{{ t.download }}</a>
      <button type="button" :class="button" @click="toggleLang">{{ t.otherLanguage }}</button>
      <button type="button" :class="button" :aria-label="dark ? t.toLight : t.toDark" @click="toggleTheme">
        <IconSun v-if="dark" />
        <IconMoon v-else />
      </button>
      <a :class="button" href="https://github.com/mamsm-dev/MultiAudio" aria-label="GitHub"><IconGitHub /></a>
    </div>
  </header>
</template>
