import { defineConfig, presetIcons, presetWind4 } from 'unocss'

export default defineConfig({
  presets: [
    presetWind4(),
    presetIcons({
      extraProperties: { display: 'inline-block' },
    }),
  ],
  content: {
    filesystem: ['index.html', 'src/**/*.rs'],
    pipeline: {
      include: [/\.(rs|html|[jt]sx?)($|\?)/],
    },
  },
  theme: {
    fontFamily: {
      sans: ['Inter Variable', 'sans-serif'],
    },
  },
})
