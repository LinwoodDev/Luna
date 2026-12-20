import { initSearch } from "./search.js";
import { initDownload } from "./download.js";

function initCollection(filters) {
  const params = new URLSearchParams(location.search);
  const types = filters.querySelectorAll("nav a[data-type]");
  const onlyType = types.length === 1 ? types[0].dataset.type : "";
  const type = onlyType || params.get("type") || "";
  const category = type && params.get("category") || "";
  filters.hidden = false;
  for (const nav of filters.querySelectorAll("nav")) {
    const parent = nav.dataset.parent;
    nav.hidden = parent ? parent !== type : types.length < 2;
    for (const link of nav.querySelectorAll("a")) {
      const selected = parent ? (link.dataset.category || "") === category
        : (link.dataset.type || "") === type;
      if (selected) link.setAttribute("aria-current", "page");
    }
  }
  const input = filters.querySelector("#collection-query");
  input.value = params.get("q") || "";
  if (location.hash === "#collection-query") input.focus();
  const items = Array.from(document.querySelectorAll(".collection-grid li"), item => {
    const matches = (!type || item.dataset.type === type) &&
      (!category || Array.from(item.querySelectorAll("[data-category]"))
        .some(tag => tag.dataset.category === category));
    item.querySelector(".card-type").hidden = !!type;
    return { item, matches, text: (item.dataset.search + " " + item.textContent).toLowerCase() };
  });

  function update() {
    const query = input.value.trim();
    const words = query.toLowerCase().split(/\s+/);
    let count = 0;
    for (const { item, matches, text } of items) {
      item.hidden = !matches || !words.every(word => text.includes(word));
      if (!item.hidden) count++;
    }
    document.getElementById("collection-empty").hidden = count > 0;
    document.getElementById("collection-count").textContent =
      count === 1 ? "1 asset" : count + " assets";

    function withQuery(href) {
      const url = new URL(href);
      if (query) url.searchParams.set("q", query);
      else url.searchParams.delete("q");
      return url.href;
    }
    for (const link of filters.querySelectorAll("nav a")) link.href = withQuery(link.href);
    const href = withQuery(location.href);
    if (href !== location.href) history.replaceState(history.state, "", href);
    const skip = document.querySelector(".skip-link");
    if (skip) skip.href = location.pathname + location.search + "#content";
  }

  input.addEventListener("input", update);
  input.form.addEventListener("submit", event => {
    event.preventDefault();
    update();
  });
  update();
}

function initPage() {
  const filters = document.getElementById("collection-filters");
  if (filters) initCollection(filters);
  if (document.getElementById("search-input")) return initSearch();
  if (document.getElementById("downloadBtn")) initDownload();
}

initPage();

function focusSearch() {
  const input = document.querySelector('main form[role="search"] input[type="search"]');
  if (!input) return false;
  input.focus();
  input.select();
  return true;
}

document.addEventListener("keydown", event => {
  if (event.defaultPrevented || event.isComposing || event.altKey || event.shiftKey ||
      event.target.isContentEditable || event.target.closest("input, textarea, select")) return;
  const modified = event.ctrlKey || event.metaKey;
  if (modified ? event.key.toLowerCase() !== "k" : event.key !== "/") return;
  const link = document.querySelector(".search-shortcut");
  if (!link) return;
  event.preventDefault();
  if (!focusSearch()) link.click();
});

document.addEventListener("click", event => {
  if (event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  if (event.target.closest(".search-shortcut") &&
      document.querySelector("#collection-query, #search-input") && focusSearch()) {
    event.preventDefault();
  }
});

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
