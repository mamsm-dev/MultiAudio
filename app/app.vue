<script setup lang="ts">
const { lang, t, restore } = useLang()
const { dark } = useTheme()
const base = useRuntimeConfig().app.baseURL

useHead({
  title: () => t.value.title,
  htmlAttrs: { lang: () => lang.value, dir: () => (lang.value === 'fa' ? 'rtl' : 'ltr') },
  meta: [
    { name: 'description', content: () => t.value.description },
    { property: 'og:image', content: `https://mamsm-dev.github.io${base}img/og-banner.png` },
    { property: 'og:image:width', content: '1672' },
    { property: 'og:image:height', content: '941' },
    { property: 'og:image:alt', content: 'MultiAudio, multi-output audio' },
    { name: 'twitter:card', content: 'summary_large_image' },
    { name: 'twitter:image', content: `https://mamsm-dev.github.io${base}img/og-banner.png` },
  ],
  link: [{ rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }],
})

onMounted(restore)

const shot = computed(() => `${base}img/app-${lang.value}-${dark.value ? 'dark' : 'light'}.png`)
</script>

<template>
  <div id="top" class="min-h-screen overflow-x-clip bg-bg font-sans text-fg">
    <SiteHeader />

    <div class="relative isolate">
      <div aria-hidden="true" class="hero-pattern absolute inset-0 -z-10" />
      <section class="container-page grid items-center gap-12 py-16 sm:py-20 lg:grid-cols-2 lg:gap-16 lg:py-28">
        <div>
          <p class="kicker">{{ t.badge }}</p>
          <h1 class="font-display mt-5 text-4xl font-semibold leading-[1.15] tracking-tight [text-wrap:balance] sm:text-5xl lg:text-6xl lg:leading-[1.1]">
            {{ t.heroTitle }}
            <span class="block text-ink">{{ t.heroAccent }}</span>
          </h1>
          <p class="mt-6 max-w-xl text-base leading-[1.75] text-muted sm:text-[17px]">{{ t.heroText }}</p>
          <div class="mt-8 flex flex-wrap gap-3">
            <a href="#download" class="btn btn-primary">{{ t.download }}</a>
            <a href="https://github.com/mamsm-dev/MultiAudio" class="btn btn-ghost"><IconGitHub /> {{ t.source }}</a>
          </div>
        </div>
        <img :src="shot" :alt="t.screenshot" width="1040" height="1200" class="mx-auto w-full max-w-sm rounded-[14px] border border-line-strong">
      </section>
    </div>

    <main>
      <section id="features" class="section scroll-mt-16 border-t border-line">
        <div class="container-page">
          <SectionHeader index="01" :kicker="t.kickers[0]" :title="t.features" :text="t.featuresText" />
          <ul class="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <li v-for="([name, text], i) in t.featureList" :key="name" class="panel p-6 hover:border-ink">
              <span class="flex size-10 items-center justify-center rounded-[10px] border border-line-strong text-ink" v-html="featureIcons[i]" />
              <h3 class="font-display mt-5 text-lg font-semibold">{{ name }}</h3>
              <p class="mt-2 text-sm leading-[1.7] text-muted">{{ text }}</p>
            </li>
          </ul>
        </div>
      </section>

      <section id="how" class="section scroll-mt-16 border-t border-line">
        <div class="container-page">
          <SectionHeader index="02" :kicker="t.kickers[1]" :title="t.how" />
          <ol class="mt-12 grid gap-10 md:grid-cols-3 md:gap-8">
            <li v-for="([name, text], i) in t.steps" :key="name" class="border-t border-line-strong pt-6">
              <span class="font-mono text-sm font-medium text-ink" dir="ltr">{{ String(i + 1).padStart(2, '0') }}</span>
              <h3 class="font-display mt-3 text-lg font-semibold">{{ name }}</h3>
              <p class="mt-2 text-sm leading-[1.7] text-muted">{{ text }}</p>
            </li>
          </ol>
        </div>
      </section>

      <DownloadSection />

      <section class="container-page pb-20 sm:pb-24 lg:pb-28">
        <div class="panel max-w-3xl p-6 sm:p-8">
          <h2 class="font-display text-xl font-semibold">{{ t.notesTitle }}</h2>
          <ul class="mt-4 list-disc space-y-2 ps-5 text-sm leading-[1.7] text-muted">
            <li v-for="note in t.notes" :key="note">{{ note }}</li>
          </ul>
        </div>
      </section>
    </main>

    <footer class="border-t border-line py-8 text-center text-sm text-muted">
      {{ t.developer }}: <a href="https://github.com/mamsm-dev" class="settle underline underline-offset-4 hover:text-fg"><bdi>mamsm-dev</bdi></a>
      <p class="mt-2">
        {{ t.license }}:
        <a href="https://github.com/mamsm-dev/MultiAudio/blob/main/LICENSE" class="settle underline underline-offset-4 hover:text-fg">MIT</a>
      </p>
    </footer>
  </div>
</template>
