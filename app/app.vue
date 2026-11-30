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
  <div id="top" class="min-h-screen bg-white font-sans text-neutral-900 dark:bg-neutral-950 dark:text-neutral-100">
    <SiteHeader />

    <main class="mx-auto max-w-6xl px-4">
      <section class="grid items-center gap-10 py-16 lg:grid-cols-2">
        <div class="text-center lg:text-start">
          <h1 class="text-4xl font-black leading-tight sm:text-5xl">{{ t.heroTitle }}</h1>
          <p class="mt-5 text-lg leading-8 text-neutral-600 dark:text-neutral-400">{{ t.heroText }}</p>
          <a href="#download" class="mt-8 inline-block rounded-xl bg-primary px-8 py-3 font-bold text-neutral-950 hover:brightness-110">
            {{ t.download }}
          </a>
        </div>
        <img :src="shot" :alt="t.screenshot" width="1040" height="1200" class="mx-auto w-full max-w-sm rounded-2xl border border-neutral-200 shadow-2xl dark:border-neutral-800">
      </section>

      <section id="features" class="scroll-mt-20 py-16">
        <h2 class="text-center text-3xl font-bold">{{ t.features }}</h2>
        <ul class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <li v-for="[name, text] in t.featureList" :key="name" class="rounded-2xl border-t-4 border-primary bg-neutral-100 p-5 dark:bg-neutral-900">
            <h3 class="font-bold">{{ name }}</h3>
            <p class="mt-2 text-sm leading-7 text-neutral-600 dark:text-neutral-400">{{ text }}</p>
          </li>
        </ul>
      </section>

      <DownloadSection />

      <section class="mx-auto max-w-3xl pb-16">
        <h2 class="text-xl font-bold">{{ t.notesTitle }}</h2>
        <ul class="mt-3 list-disc space-y-2 ps-5 text-neutral-600 dark:text-neutral-400">
          <li v-for="note in t.notes" :key="note">{{ note }}</li>
        </ul>
      </section>
    </main>

    <footer class="border-t border-neutral-200 py-6 text-center text-sm text-neutral-500 dark:border-neutral-800">
      {{ t.developer }}: <a href="https://github.com/mamsm-dev" class="underline"><bdi>mamsm-dev</bdi></a>
    </footer>
  </div>
</template>
