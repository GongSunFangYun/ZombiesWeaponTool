import DefaultTheme from 'vitepress/theme'
import './custom.css'

export default {
  extends: DefaultTheme,
  setup() {
    if (typeof window === 'undefined') {
      return
    }

    const detectionKey = 'zwt-docs-language-detected'
    const path = window.location.pathname
    const isEnglishRoot = path === '/' || path === '/index.html'
    const prefersChinese = navigator.languages?.some((language) =>
      language.toLowerCase().startsWith('zh')
    )

    if (isEnglishRoot && !window.sessionStorage.getItem(detectionKey)) {
      window.sessionStorage.setItem(detectionKey, 'true')
      if (prefersChinese) {
        window.location.replace('/lang/zhs/')
      }
    }
  }
}
