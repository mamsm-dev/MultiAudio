<script setup lang="ts">
const { t } = useLang()
const releases = 'https://github.com/mamsm-dev/MultiAudio/releases'

const files = [
  { system: 'Arch Linux', type: '.pkg.tar.zst', end: '.pkg.tar.zst' },
  { system: 'Debian / Ubuntu', type: '.deb', end: '.deb' },
  { system: 'Fedora', type: '.rpm', end: '.rpm' },
  { system: 'Linux', type: 'AppImage', end: '.AppImage' },
  { system: 'Windows', type: '.exe', end: '.exe' },
  { system: 'Windows', type: '.msi', end: '.msi' },
]

const version = ref('')
const assets = ref<{ name: string, browser_download_url: string }[]>([])

// Without an answer from GitHub, every card still links to the latest release page.
const linkFor = (end: string) =>
  assets.value.find(a => a.name.endsWith(end))?.browser_download_url ?? `${releases}/latest`

onMounted(async () => {
  try {
    const res = await fetch('https://api.github.com/repos/mamsm-dev/MultiAudio/releases/latest')
    if (!res.ok) return
    const release = await res.json()
    version.value = release.tag_name
    assets.value = release.assets
  }
  catch {}
})
</script>

<template>
  <section id="download" class="section scroll-mt-16 border-t border-line">
    <div class="container-page">
      <SectionHeader index="03" :kicker="t.kickers[2]" :title="t.downloadTitle" :text="t.downloadText" />
      <p class="mt-4 min-h-6 text-sm text-muted">
        <template v-if="version">{{ t.latest }}: <bdi class="font-mono text-fg">{{ version }}</bdi></template>
      </p>
      <ul class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <li v-for="file in files" :key="file.end">
          <a :href="linkFor(file.end)" class="panel group flex items-center justify-between gap-4 p-5 hover:border-ink">
            <span>
              <!-- The block follows the page direction; bdi only isolates the Latin text. -->
              <span class="font-display block text-lg font-semibold"><bdi dir="ltr">{{ file.system }}</bdi></span>
              <span class="block font-mono text-xs text-muted"><bdi dir="ltr">{{ file.type }}</bdi></span>
            </span>
            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent text-on-accent">
              <IconDownload />
            </span>
          </a>
        </li>
      </ul>
      <p class="mt-8">
        <a :href="releases" class="settle text-sm text-muted underline underline-offset-4 hover:text-fg">{{ t.allReleases }}</a>
      </p>
    </div>
  </section>
</template>
