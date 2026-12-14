// Client for the Loco app's public API. Runs at build time (and in `astro dev`), never in the browser.
// A failed request throws, so a build can never quietly produce an empty or partial site.

export interface Tag { name: string; slug: string }
export interface Image { url: string; alt: string | null }
export interface TagCount extends Tag { post_count: number }

export interface PostSummary {
  slug: string;
  title: string;
  excerpt: string | null;
  published_at: string | null;
  cover: Image | null;
  tags: Tag[];
}

export interface PostDetail extends PostSummary {
  body_md: string;
  updated_at: string;
}

interface Page<T> {
  items: T[];
  page: number;
  page_size: number;
  total_pages: number;
  total_items: number;
}

export const API_URL = (process.env.API_URL ?? 'http://localhost:5150').replace(/\/$/, '');

export class ApiError extends Error {
  constructor(message: string, readonly status: number) {
    super(message);
  }
}

export async function getJson<T>(path: string, headers: Record<string, string> = {}): Promise<T> {
  let res: Response;
  try {
    res = await fetch(`${API_URL}${path}`, { headers: { accept: 'application/json', ...headers } });
  } catch (err) {
    throw new Error(`Can't reach the blog API at ${API_URL} (is the Loco app running?): ${err}`);
  }
  if (!res.ok) throw new ApiError(`Blog API ${path} answered ${res.status} ${res.statusText}`, res.status);
  return (await res.json()) as T;
}

let allPosts: Promise<PostSummary[]> | undefined;

/** Every published post, newest first. Fetched once per build and shared by all pages. */
export function getAllPosts(): Promise<PostSummary[]> {
  allPosts ??= (async () => {
    const posts: PostSummary[] = [];
    for (let page = 1; ; page++) {
      const res = await getJson<Page<PostSummary>>(`/api/public/posts?page=${page}&page_size=100`);
      posts.push(...res.items);
      if (page >= res.total_pages) return posts;
    }
  })();
  return allPosts;
}

export function getPost(slug: string): Promise<PostDetail> {
  return getJson<PostDetail>(`/api/public/posts/${encodeURIComponent(slug)}`);
}

export function getTags(): Promise<TagCount[]> {
  return getJson<TagCount[]>('/api/public/tags');
}
