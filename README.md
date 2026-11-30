# MultiAudio website

وبسایت برنامه MultiAudio با Nuxt 4، Vue 3 و Tailwind CSS. / The MultiAudio website.

```bash
npm install
npm run dev       # http://localhost:3000
npm run generate  # static output in .output/public
```

متن‌های دو زبان در `app/composables/useLang.ts` هستند.

## انتشار / Deployment
هر پوش روی شاخه `website` سایت را می‌سازد و روی شاخه `gh-pages` می‌گذارد (GitHub Pages).
