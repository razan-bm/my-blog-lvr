import rss from '@astrojs/rss';
import type { APIContext } from 'astro';
import { SITE_DESCRIPTION, SITE_TITLE } from '../config';
import { getAllPosts } from '../lib/api';

export async function GET(context: APIContext) {
  const posts = await getAllPosts();
  return rss({
    title: SITE_TITLE,
    description: SITE_DESCRIPTION,
    site: context.site!,
    items: posts.map((post) => ({
      title: post.title,
      link: `/posts/${post.slug}/`,
      description: post.excerpt ?? undefined,
      pubDate: post.published_at ? new Date(post.published_at) : undefined,
      categories: post.tags.map((t) => t.name),
    })),
  });
}
