import UnoCSS from 'unocss/vite'
import { defineConfig } from 'vite'

export default defineConfig({
  base: '/lt/',
  plugins: [
    UnoCSS(),
    {
      name: 'gh-pages-404',
      apply: 'build',
      enforce: 'post',
      generateBundle(_, bundle) {
        const index = bundle['index.html']
        if (index?.type === 'asset') {
          this.emitFile({ type: 'asset', fileName: '404.html', source: index.source })
        }
      },
    },
  ],
  server: {
    fs: {
      allow: ['.', './pkg'],
    },
  },
})
