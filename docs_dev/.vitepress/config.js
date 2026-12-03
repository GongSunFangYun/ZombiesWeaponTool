import { defineConfig } from 'vitepress'

const siteTitle = 'ZombiesWeaponTool'

const englishSidebar = [
  { text: 'Home', link: '/' },
  { text: 'Workflow', link: '/workflows' },
  { text: 'Configuration Files and Presets', link: '/configuration' },
  { text: 'Troubleshooting', link: '/troubleshooting' }
]

const chineseSidebar = [
  { text: '万物起源', link: '/lang/zhs/' },
  { text: '业务逻辑与界面交互', link: '/lang/zhs/workflows' },
  { text: '配置文件与逻辑设定', link: '/lang/zhs/configuration' },
  { text: '常见问题', link: '/lang/zhs/troubleshooting' }
]

export default defineConfig({
  base: '/',
  title: siteTitle,
  description: 'ZombiesWeaponTool help documentation',
  lang: 'en-US',
  cleanUrls: false,
  lastUpdated: false,
  srcExclude: ['README.md', 'node_modules/**'],
  outDir: '../docs',
  locales: {
    root: {
      label: 'English',
      lang: 'en-US',
      title: siteTitle,
      description: 'ZombiesWeaponTool help documentation',
      themeConfig: {
        sidebar: englishSidebar,
        outline: { label: 'On this page' },
        docFooter: { prev: 'Previous page', next: 'Next page' },
        darkModeSwitchLabel: 'Appearance',
        sidebarMenuLabel: 'Menu',
        returnToTopLabel: 'Return to top',
        langMenuLabel: 'Language'
      }
    },
    'lang/zhs': {
      label: '简体中文',
      lang: 'zh-CN',
      title: siteTitle,
      description: 'ZombiesWeaponTool 帮助文档',
      themeConfig: {
        sidebar: chineseSidebar,
        outline: { label: '本页目录' },
        docFooter: { prev: '上一页', next: '下一页' },
        darkModeSwitchLabel: '外观',
        sidebarMenuLabel: '菜单',
        returnToTopLabel: '返回顶部',
        langMenuLabel: '语言'
      }
    }
  },
  themeConfig: {
    logo: '/favicon.ico',
    siteTitle,
    socialLinks: [
      { icon: 'github', link: 'https://github.com/GongSunFangYun/ZombiesWeaponTool' }
    ],
    search: {
      provider: 'local',
      options: {
        locales: {
          '/': {
            translations: {
              button: { buttonText: 'Search' },
              modal: {
                displayDetails: 'Display detailed list',
                resetButtonTitle: 'Reset search',
                backButtonTitle: 'Close search',
                noResultsText: 'No results for',
                footer: {
                  selectText: 'to select',
                  navigateText: 'to navigate',
                  closeText: 'to close'
                }
              }
            }
          },
          'lang/zhs': {
            translations: {
              button: { buttonText: '搜索' },
              modal: {
                displayDetails: '显示详细列表',
                resetButtonTitle: '重置搜索',
                backButtonTitle: '关闭搜索',
                noResultsText: '没有找到结果',
                footer: {
                  selectText: '选择',
                  navigateText: '导航',
                  closeText: '关闭'
                }
              }
            }
          }
        }
      }
    }
  },
  vite: {
    build: {
      emptyOutDir: true
    }
  },
  head: [
    ['link', { rel: 'icon', href: '/favicon.ico', type: 'image/x-icon' }],
    ['meta', { name: 'theme-color', content: '#0b7974' }],
    ['meta', { property: 'og:title', content: `${siteTitle} Help` }],
    ['meta', { property: 'og:description', content: 'Help for controls, configuration, presets and runtime behavior.' }]
  ]
})
