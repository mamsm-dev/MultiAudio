<script setup lang="ts">
const { t, toggle: toggleLang } = useLang()
const { dark, toggle: toggleTheme } = useTheme()
const base = useRuntimeConfig().app.baseURL

const control = 'settle flex h-10 min-w-10 items-center justify-center rounded-[10px] border border-line-strong px-3 text-sm hover:border-ink'
const link = 'settle px-3 text-sm text-muted hover:text-fg'
</script>

<template>
  <header class="sticky top-0 z-10 border-b border-line bg-bg/85 backdrop-blur">
    <div class="container-page flex items-center gap-2 py-3">
      <a href="#top" class="me-auto flex items-center gap-2.5">
        <img :src="`${base}favicon.svg`" alt="" width="32" height="32" class="rounded-lg">
        <bdi class="font-display hidden text-lg font-semibold tracking-tight min-[420px]:inline">MultiAudio</bdi>
      </a>
      <a href="#features" :class="[link, 'hidden sm:block']">{{ t.features }}</a>
      <a href="#how" :class="[link, 'hidden sm:block']">{{ t.how }}</a>
      <a href="#download" :class="link">{{ t.download }}</a>
      <button type="button" :class="control" @click="toggleLang">{{ t.otherLanguage }}</button>
      <button type="button" :class="control" :aria-label="dark ? t.toLight : t.toDark" @click="toggleTheme">
        <IconSun v-if="dark" />
        <IconMoon v-else />
      </button>
      <a :class="control" href="https://github.com/mamsm-dev/MultiAudio" aria-label="GitHub"><IconGitHub /></a>
    </div>
  </header>
</template>
