import { serve, file } from "bun";

const PROXY_TARGET = process.env.OPTIMUS_BACKEND || "http://optimus-server:3000";

serve({
  port: 80,
  async fetch(req) {
    const url = new URL(req.url);

    if (url.pathname.startsWith("/health") || url.pathname.startsWith("/extract")) {
      const proxyUrl = url.pathname + url.search;
      return fetch(PROXY_TARGET + proxyUrl, {
        method: req.method,
        headers: req.headers,
        body: req.body,
      });
    }

    if (url.pathname === "/") {
      return new Response(file("./dist/index.html"));
    }

    const filePath = "./dist" + url.pathname;
    const f = file(filePath);
    if (await f.exists()) {
      return new Response(f);
    }

    return new Response(file("./dist/index.html"));
  },
});

console.log(`Optimus frontend running on port 80, proxying API to ${PROXY_TARGET}`);
