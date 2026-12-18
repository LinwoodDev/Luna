import { initSearch } from "./search.js";
import { initDownload } from "./download.js";

function initPage() {
  if (document.getElementById("search-input")) return initSearch();
  if (document.getElementById("downloadBtn")) initDownload();
}

initPage();

if (window.navigation && "intercept" in NavigateEvent.prototype) {
  const root = new URL(document.baseURI);
  const pages = new Map();

  function isPage(url) {
    return url.origin === location.origin && url.pathname.startsWith(root.pathname)
      && /(?:\/|\.html)$/.test(url.pathname) && (!url.hash || url.hash === "#content");
  }

  // Queries filter the same static HTML. Share in-flight requests with clicks.
  function load(url) {
    const key = url.pathname;
    if (!pages.has(key)) {
      if (pages.size >= 24) pages.delete(pages.keys().next().value);
      const request = fetch(new URL(key, location.origin)).then(async response => {
        if (!response.ok || response.redirected ||
            !response.headers.get("content-type")?.includes("text/html")) return null;
        const html = await response.text();
        if (/\bno-(cache|store)\b/i.test(response.headers.get("cache-control")) && pages.get(key) === request) {
          pages.delete(key);
        }
        return html;
      }).catch(() => null);
      pages.set(key, request);
      request.then(html => {
        if (!html && pages.get(key) === request) pages.delete(key);
      });
    }
    return pages.get(key);
  }

  function preload(event) {
    const link = event.target.closest("a[href]:not([target]):not([download])");
    if (!link || navigator.connection?.saveData) return;
    const url = new URL(link.href);
    if (isPage(url) && url.pathname !== location.pathname) load(url);
  }

  document.addEventListener("pointerover", preload);
  document.addEventListener("focusin", preload);

  navigation.addEventListener("navigate", event => {
    const url = new URL(event.destination.url);
    if (!event.canIntercept || event.hashChange || event.downloadRequest !== null ||
        event.navigationType === "reload" || !isPage(url)) return;
    if (event.navigationType === "traverse") {
      if (!event.destination.sameDocument) return;
    } else if (!event.sourceElement?.closest("a[href], form[role=search]")) {
      // Leave programmatic URL updates (including search filters) alone.
      return;
    }

    event.intercept({
      focusReset: "manual",
      async handler() {
        const html = await load(url);
        if (event.signal.aborted) return;
        const next = html ? new DOMParser().parseFromString(html, "text/html") : null;
        const main = next?.querySelector("main");
        if (!main?.querySelector("#content") || next.querySelector("base")?.href !== root.href) {
          location.reload();
          return;
        }

        main.querySelectorAll("noscript").forEach(node => node.remove());
        document.title = next.title;
        document.querySelector('meta[property="og:title"]').content =
          next.querySelector('meta[property="og:title"]')?.content || next.title;
        document.querySelector(".skip-link").href = url.pathname + url.search + "#content";
        document.querySelector("main").replaceWith(main);
        (main.querySelector("[autofocus]") || main.querySelector("#content"))
          .focus({ preventScroll: true });
        // Let the browser restore history scroll once search results have mounted.
        await initPage();
      },
    });
  });
}
