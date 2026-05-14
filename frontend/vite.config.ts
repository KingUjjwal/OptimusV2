import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  server: {
    proxy: {
      '/health': 'http://127.0.0.1:3000',
      '/extract': 'http://127.0.0.1:3000',
    },
  },
})
