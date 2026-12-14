import { createMarkdownProcessor } from '@astrojs/markdown-remark';

// Astro's own Markdown pipeline (GitHub-flavoured Markdown, Shiki code highlighting),
// created once and reused for every post.
let processor: ReturnType<typeof createMarkdownProcessor> | undefined;

export async function renderMarkdown(markdown: string): Promise<string> {
  processor ??= createMarkdownProcessor({
    shikiConfig: { themes: { light: 'github-light', dark: 'github-dark' } },
  });
  const { code } = await (await processor).render(markdown);
  return code;
}
