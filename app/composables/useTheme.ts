export function useTheme() {
  const dark = useState('dark', () => false)

  const apply = (value: boolean) => {
    dark.value = value
    document.documentElement.classList.toggle('dark', value)
  }

  const toggle = () => {
    apply(!dark.value)
    try { localStorage.setItem('theme', dark.value ? 'dark' : 'light') } catch {}
  }

  // The inline head script has already set the class; read it back.
  onMounted(() => { dark.value = document.documentElement.classList.contains('dark') })

  return { dark, toggle }
}
