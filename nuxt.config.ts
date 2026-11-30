import tailwindcss from '@tailwindcss/vite'

// Applies the saved theme and language before the first paint, to avoid a flash.
const restore = `try{var d=document.documentElement,t=localStorage.getItem('theme'),l=localStorage.getItem('lang');
if(t?t==='dark':matchMedia('(prefers-color-scheme: dark)').matches)d.classList.add('dark');
if(l==='fa'){d.lang='fa';d.dir='rtl'}}catch(e){}`

export default defineNuxtConfig({
  compatibilityDate: '2026-11-30',
  telemetry: false,
  css: ['~/assets/css/main.css'],
  vite: { plugins: [tailwindcss()] },
  app: {
    head: {
      meta: [{ name: 'viewport', content: 'width=device-width, initial-scale=1' }],
      script: [{ innerHTML: restore, tagPosition: 'head' }],
    },
  },
})
