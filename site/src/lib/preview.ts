import { getJson, type PostDetail } from './api';

// Drafts come from the token-protected /api/preview endpoints, which only the local CMS serves.
export function getPreviewPost(pid: string): Promise<PostDetail> {
  const token = process.env.PREVIEW_TOKEN;
  if (!token) throw new Error('PREVIEW_TOKEN is not set, so drafts cannot be previewed');
  return getJson<PostDetail>(`/api/preview/posts/${encodeURIComponent(pid)}`, { 'x-preview-token': token });
}
