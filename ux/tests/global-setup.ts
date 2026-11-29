import { rmSync } from 'node:fs';
import { createServer, type Server } from 'node:net';
import { resolve } from 'node:path';
import { adapter } from '../adapter.ts';
import { serve } from '../core/site.ts';

/** A proxy that answers every request 403 with the header `x-closed-proxy` and forwards none (a `CONNECT` fails the same way). */
async function closedProxy(): Promise<{ url: string; server: Server }> {
  const server = createServer((socket) => {
    socket.on('error', () => socket.destroy());
    socket.once('data', () => socket.end('HTTP/1.1 403 Forbidden\r\nx-closed-proxy: 1\r\ncontent-length: 0\r\nconnection: close\r\n\r\n'));
  });
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const addr = server.address();
  if (!addr || typeof addr === 'string') throw new Error('closed proxy has no port');
  return { url: `http://127.0.0.1:${addr.port}`, server };
}

export default async function globalSetup(): Promise<() => Promise<void>> {
  const out = resolve(import.meta.dirname, '..', process.env.UX_OUT ?? '.out/check');
  rmSync(resolve(out, 'results'), { recursive: true, force: true });
  const root = resolve(import.meta.dirname, '..', adapter.site.buildDir);
  const { url, server } = await serve(root, adapter.site.basePath);
  const proxy = await closedProxy();
  process.env.UX_BASE_URL = url;
  process.env.UX_CLOSED_PROXY = proxy.url;
  return async () => {
    await new Promise<void>((ok) => server.close(() => ok()));
    await new Promise<void>((ok) => proxy.server.close(() => ok()));
  };
}
