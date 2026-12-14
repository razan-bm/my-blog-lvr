// @ts-check
import { defineConfig } from 'astro/config';

// https://astro.build/config
export default defineConfig({
  // Final address for canonical links, RSS and the sitemap; set when the Cloudflare project exists
  site: process.env.SITE_URL ?? 'https://my-blog.pages.dev',
  trailingSlash: 'always',
});
