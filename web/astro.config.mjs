import { defineConfig } from 'astro/config';

export default defineConfig({
  site: 'https://distnc.my.id',
  output: 'static',
  build: {
    assets: '_assets',
  },
});
