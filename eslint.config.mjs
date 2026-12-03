import antfu from '@antfu/eslint-config'

export default antfu({
  gitignore: { recursive: true },
  typescript: true,
  unocss: { attributify: false },
  toml: false,
  yaml: false,
}, {
  rules: {
    'curly': ['error', 'all'],
    'no-console': 'warn',

    'style/brace-style': ['error', '1tbs'],
    'style/max-len': [
      'error',
      { code: 120 },
    ],

    'perfectionist/sort-imports': [
      'error',
      {
        groups: [
          'value-builtin',
          'value-external',
          'value-internal',
          'value-parent',
          'value-sibling',
          'value-index',
          'type-import',
          'unknown',
        ],
        newlinesBetween: 1,
      },
    ],
  },
})
