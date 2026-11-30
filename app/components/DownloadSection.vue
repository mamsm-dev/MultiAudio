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
  <section id="download" class="scroll-mt-20 py-20">
    <h2 class="text-center text-3xl font-black">{{ t.downloadTitle }}</h2>
    <p class="mt-3 text-center text-neutral-600 dark:text-neutral-400">{{ t.downloadText }}</p>
    <p class="mt-2 min-h-6 text-center text-sm text-neutral-500">
      <template v-if="version">{{ t.latest }}: <bdi>{{ version }}</bdi></template>
    </p>
    <ul class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <li v-for="file in files" :key="file.end">
        <a :href="linkFor(file.end)" class="card group flex items-center justify-between gap-4 p-5">
          <span>
            <!-- The block follows the page direction; bdi only isolates the Latin text. -->
            <span class="block text-lg font-bold"><bdi dir="ltr">{{ file.system }}</bdi></span>
            <span class="block text-sm text-primary-ink dark:text-primary"><bdi dir="ltr">{{ file.type }}</bdi></span>
          </span>
          <span class="flex size-11 shrink-0 transition-colors items-center justify-center rounded-full bg-primary/10 text-primary-ink group-hover:bg-primary group-hover:text-neutral-950 dark:text-primary">
            <IconDownload />
          </span>
        </a>
      </li>
    </ul>
    <p class="mt-8 text-center">
      <a :href="releases" class="underline underline-offset-4 hover:text-primary">{{ t.allReleases }}</a>
    </p>
  </section>
</template>
