<script setup lang="ts">
const { lang, t, restore } = useLang()
const { dark } = useTheme()
const base = useRuntimeConfig().app.baseURL

useHead({
  title: () => t.value.title,
  htmlAttrs: { lang: () => lang.value, dir: () => (lang.value === 'fa' ? 'rtl' : 'ltr') },
  meta: [{ name: 'description', content: () => t.value.description }],
  link: [{ rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }],
})

onMounted(restore)

const shot = computed(() => `${base}img/app-${lang.value}-${dark.value ? 'dark' : 'light'}.png`)
</script>

<template>
  <div id="top" class="min-h-screen overflow-x-clip bg-white font-sans text-neutral-900 dark:bg-neutral-950 dark:text-neutral-100">
    <SiteHeader />

    <div class="relative isolate">
      <!-- Soft accent glow and grid behind the hero -->
      <div aria-hidden="true" class="hero-backdrop absolute inset-0 -z-10" />
      <section class="mx-auto grid max-w-6xl items-center gap-12 px-4 py-20 lg:grid-cols-2 lg:py-28">
        <div class="text-center lg:text-start">
          <p class="inline-block rounded-full border border-primary/40 bg-primary/10 px-4 py-1 text-sm text-primary-ink dark:text-primary">
            {{ t.badge }}
          </p>
          <h1 class="mt-6 text-4xl font-black leading-tight sm:text-5xl sm:leading-tight">
            {{ t.heroTitle }}
            <span class="block text-primary">{{ t.heroAccent }}</span>
          </h1>
          <p class="mt-6 text-lg leading-8 text-neutral-600 dark:text-neutral-400">{{ t.heroText }}</p>
          <div class="mt-8 flex flex-wrap justify-center gap-3 lg:justify-start">
            <a href="#download" class="flex items-center justify-center rounded-xl bg-primary px-8 py-3 text-center font-bold text-neutral-950 shadow-lg shadow-primary/30 hover:brightness-110">
              {{ t.download }}
            </a>
            <a href="https://github.com/mamsm-dev/MultiAudio" class="flex items-center gap-2 rounded-xl border border-neutral-300 px-6 py-3 hover:border-primary dark:border-neutral-700">
              <IconGitHub /> {{ t.source }}
            </a>
          </div>
        </div>
        <img :src="shot" :alt="t.screenshot" width="1040" height="1200" class="mx-auto w-full max-w-sm rounded-3xl border border-neutral-200 shadow-2xl shadow-primary/20 dark:border-neutral-800">
      </section>
    </div>

    <main>
      <section id="features" class="mx-auto max-w-6xl scroll-mt-20 px-4 py-20">
        <h2 class="text-center text-3xl font-black">{{ t.features }}</h2>
        <p class="mt-3 text-center text-neutral-600 dark:text-neutral-400">{{ t.featuresText }}</p>
        <ul class="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
          <li v-for="([name, text], i) in t.featureList" :key="name" class="card p-6">
            <span class="flex size-12 items-center justify-center rounded-2xl bg-primary/10 text-primary-ink dark:text-primary" v-html="featureIcons[i]" />
            <h3 class="mt-4 text-lg font-bold">{{ name }}</h3>
            <p class="mt-2 text-sm leading-7 text-neutral-600 dark:text-neutral-400">{{ text }}</p>
          </li>
        </ul>
      </section>

      <section id="how" class="scroll-mt-16 border-y border-neutral-200 bg-neutral-50 py-20 dark:border-neutral-800 dark:bg-neutral-900/40">
        <div class="mx-auto max-w-6xl px-4">
          <h2 class="text-center text-3xl font-black">{{ t.how }}</h2>
          <ol class="mt-10 grid gap-8 md:grid-cols-3">
            <li v-for="([name, text], i) in t.steps" :key="name" class="text-center">
              <span class="mx-auto flex size-14 items-center justify-center rounded-full bg-primary text-xl font-black text-neutral-950">
                {{ (i + 1).toLocaleString(lang === 'fa' ? 'fa-IR' : 'en-US') }}
              </span>
              <h3 class="mt-4 text-lg font-bold">{{ name }}</h3>
              <p class="mt-2 text-sm leading-7 text-neutral-600 dark:text-neutral-400">{{ text }}</p>
            </li>
          </ol>
        </div>
      </section>

      <div class="mx-auto max-w-6xl px-4">
        <DownloadSection />

        <section class="mx-auto mb-20 max-w-3xl rounded-2xl border border-primary/30 bg-primary/5 p-6">
          <h2 class="text-xl font-bold">{{ t.notesTitle }}</h2>
          <ul class="mt-3 list-disc space-y-2 ps-5 text-sm leading-7 text-neutral-600 dark:text-neutral-400">
            <li v-for="note in t.notes" :key="note">{{ note }}</li>
          </ul>
        </section>
      </div>
    </main>

    <footer class="border-t border-neutral-200 py-8 text-center text-sm text-neutral-500 dark:border-neutral-800">
      {{ t.developer }}: <a href="https://github.com/mamsm-dev" class="underline hover:text-primary"><bdi>mamsm-dev</bdi></a>
      <p class="mt-2">
        {{ t.license }}:
        <a href="https://github.com/mamsm-dev/MultiAudio/blob/main/LICENSE" class="underline hover:text-primary">MIT</a>
      </p>
    </footer>
  </div>
</template>
