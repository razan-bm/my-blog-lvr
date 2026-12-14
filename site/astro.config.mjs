// @ts-check
import { cp, stat } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import sitemap from '@astrojs/sitemap';
import { defineConfig } from 'astro/config';

const API_URL = process.env.API_URL ?? 'http://localhost:5150';
// The CMS's uploads; `../storage/media` is right both on the host and in the site container
const MEDIA_DIR = fileURLToPath(new URL(process.env.MEDIA_DIR ?? '../storage/media', import.meta.url));

/** @returns {import('astro').AstroIntegration} */
function copyMedia() {
  return {
    name: 'copy-media',
    hooks: {
      'astro:build:done': async ({ dir, logger }) => {
        const exists = await stat(MEDIA_DIR).then((s) => s.isDirectory(), () => false);
        if (!exists) return logger.warn(`No media folder at ${MEDIA_DIR}, skipping`);
        await cp(MEDIA_DIR, fileURLToPath(new URL('media/', dir)), { recursive: true });
        logger.info(`Copied ${MEDIA_DIR} to dist/media`);
      },
    },
  };
}

/** Draft preview for the dashboard's Preview button; never part of a build. @returns {import('astro').AstroIntegration} */
function devPreview() {
  return {
    name: 'dev-preview',
    hooks: {
      'astro:config:setup': ({ command, injectRoute }) => {
        if (command === 'dev') injectRoute({ pattern: '/preview/[pid]', entrypoint: './src/preview/PreviewPost.astro' });
      },
    },
  };
}

// https://astro.build/config
export default defineConfig({
  // Final address for canonical links, RSS and the sitemap; set when the Cloudflare project exists
  site: process.env.SITE_URL ?? 'https://my-blog.pages.dev',
  trailingSlash: 'always',
  integrations: [
    sitemap({ filter: (page) => !/\/404\b/.test(new URL(page).pathname) }),
    copyMedia(),
    devPreview(),
  ],
  vite: {
    // In dev, images come straight from the Loco app
    server: { proxy: { '/media': API_URL } },
  },
});
