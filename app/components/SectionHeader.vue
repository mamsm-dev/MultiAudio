<script setup lang="ts">
defineProps<{ index: string, kicker: string, title: string, text?: string }>()
</script>

<template>
  <header class="max-w-2xl">
    <p class="kicker">
      <span class="font-mono tracking-normal" dir="ltr">{{ index }}</span>
      <span aria-hidden="true"> / </span>{{ kicker }}
    </p>
    <h2 class="font-display mt-3 text-[1.75rem] font-semibold leading-[1.2] tracking-tight text-fg sm:text-4xl lg:text-[2.75rem]">{{ title }}</h2>
    <p v-if="text" class="mt-4 text-base leading-[1.7] text-muted">{{ text }}</p>
  </header>
</template>
