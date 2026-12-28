import { initSearch, lastSearch } from "./search.js";
import { initDownload } from "./download.js";

function initCollection(filters) {
  const types = filters.querySelectorAll("nav a[data-type]");
  const onlyType = types.length === 1 ? types[0].dataset.type : "";
  const input = document.getElementById("collection-query");
  const sort = document.getElementById("collection-sort");
  const reset = document.getElementById("collection-reset");
  const detailed = document.getElementById("collection-advanced");
  const items = Array.from(document.querySelectorAll(".collection-grid li"), item => ({
    item,
    name: item.querySelector("strong").textContent,
    typeLabel: item.querySelector(".card-type"),
    categories: Array.from(item.querySelectorAll("[data-category]"), tag => tag.dataset.category),
    text: (item.dataset.search + " " + item.textContent).toLowerCase(),
  }));
  filters.hidden = input.form.hidden = sort.hidden = false;
  if (detailed) detailed.hidden = false;
  if (location.hash === "#collection-query") input.focus();

  let hasFilter;
  let lastSort;
  function readLocation() {
    const params = new URLSearchParams(location.search);
    const type = onlyType || Array.from(types).find(link => link.dataset.type === params.get("type"))?.dataset.type || "";
    const group = Array.from(filters.querySelectorAll("nav[data-parent]")).find(nav => nav.dataset.parent === type);
    const category = Array.from(group?.querySelectorAll("[data-category]") || [])
      .find(link => link.dataset.category === params.get("category"))?.dataset.category || "";
    // Old bookmarks may name a type or category that the registry removed.
    if ((params.has("type") && params.get("type") !== type) || (params.has("category") && !category)) {
      const url = new URL(location.href);
      if (params.get("type") !== type) url.searchParams.delete("type");
      if (!category) url.searchParams.delete("category");
      if (location.href !== url.href) history.replaceState(history.state, "", url);
    }
    hasFilter = !!category || (!!type && !onlyType);
    input.value = params.get("q") || "";
    sort.value = ["author", "reverse"].includes(params.get("sort")) ? params.get("sort") : "name";
    for (const nav of filters.querySelectorAll("nav")) {
      const parent = nav.dataset.parent;
      nav.hidden = parent ? parent !== type || !nav.querySelector("[data-category]") : types.length < 2;
      for (const link of nav.querySelectorAll("a")) {
        const selected = parent ? (link.dataset.category || "") === category
          : (link.dataset.type || "") === type;
        if (selected) link.setAttribute("aria-current", "page");
        else link.removeAttribute("aria-current");
      }
    }
    for (const entry of items) {
      entry.matches = (!type || entry.item.dataset.type === type) &&
        (!category || entry.categories.includes(category));
      entry.typeLabel.hidden = !!type;
    }
    orderItems();
    update();
  }

  function orderItems() {
    if (lastSort === sort.value) return;
    lastSort = sort.value;
    const grid = document.querySelector(".collection-grid");
    const direction = sort.value === "reverse" ? -1 : 1;
    items.sort((a, b) => {
      const byAuthor = sort.value === "author" && a.item.dataset.author.localeCompare(b.item.dataset.author);
      return byAuthor || direction * a.name.localeCompare(b.name);
    });
    grid.replaceChildren(...items.map(entry => entry.item));
  }

  function update() {
    const query = input.value.trim();
    const words = query.toLowerCase().split(/\s+/);
    let count = 0;
    for (const { item, matches, text } of items) {
      item.hidden = !matches || !words.every(word => text.includes(word));
      if (!item.hidden) count++;
    }
    const filtered = query || hasFilter;
    reset.hidden = !filtered;
    document.getElementById("collection-empty").hidden = count > 0;
    document.getElementById("collection-count").textContent = filtered
      ? count + " of " + items.length + (items.length === 1 ? " asset" : " assets")
      : count === 1 ? "1 asset" : count + " assets";

    function withQuery(href, term = query) {
      const url = new URL(href);
      if (sort.value === "name") url.searchParams.delete("sort");
      else url.searchParams.set("sort", sort.value);
      if (term) url.searchParams.set("q", term);
      else url.searchParams.delete("q");
      return url.href;
    }
    for (const link of filters.querySelectorAll("nav a")) link.href = withQuery(link.href);
    reset.href = withQuery(reset.href, "");
    if (detailed) {
      const current = new URLSearchParams(location.search);
      const target = new URL(detailed.href);
      const type = current.get("type");
      if (type && !onlyType) target.searchParams.set("type", type);
      else target.searchParams.delete("type");
      const category = current.get("category");
      if (category) target.searchParams.set("include_category", category);
      else target.searchParams.delete("include_category");
      detailed.href = withQuery(target.href);
    }
    const href = withQuery(location.href);
    if (href !== location.href) history.replaceState(history.state, "", href);
    const skip = document.querySelector(".skip-link");
    if (skip) skip.href = location.pathname + location.search + "#content";
  }

  // Keep the focused filter and scroll position when switching results.
  function followFilter(event) {
    const link = event.target.closest("a");
    if (!link || link.hash || event.defaultPrevented || event.button || event.metaKey ||
        event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    if (location.href !== link.href) history.pushState(null, "", link.href);
    readLocation();
    if (link === reset) input.focus({ preventScroll: true });
  }
  filters.addEventListener("click", followFilter);
  reset.addEventListener("click", followFilter);
  sort.addEventListener("change", () => {
    orderItems();
    update();
  });
  input.addEventListener("input", update);
  input.form.addEventListener("submit", event => {
    event.preventDefault();
    update();
  });
  readLocation();
  return readLocation;
}

// Keep return context in the asset history entry. Never put it in a shared asset URL.
function browseOrigin(link) {
  if (link.closest(".collection-grid, #search-list")) {
    return { url: location.href.split("#")[0], y: window.scrollY };
  }
  if (link.matches(".collection-back, .asset-tabs a, .asset-preview, .download-details, .release-list a.btn, .asset-header a, .author-assets .search-link")) {
    return history.state?.browseOrigin;
  }
}

// On full document navigations pass the origin once, only to the clicked destination.
const handoffKey = "luna:browse";
function takeOrigin() {
  try {
    const handoff = sessionStorage.getItem(handoffKey);
    sessionStorage.removeItem(handoffKey);
    const pending = JSON.parse(handoff);
    if (pending?.to === location.href && pending.from === document.referrer) return pending.origin;
  } catch { /* Storage can be disabled. Keep ordinary links usable. */ }
}

let restoreCollection;
async function initPage(origin) {
  const back = document.querySelector(".collection-back");
  const shortcut = document.querySelector(".search-shortcut");
  const searchPage = new URL("search.html", document.baseURI).href;
  if (shortcut?.href === searchPage) shortcut.href = lastSearch();
  if (back) {
    origin ??= history.state?.browseOrigin;
    const valid = origin && typeof origin.url === "string" && Number.isFinite(origin.y);
    const fromSearch = valid && (origin.url === searchPage || origin.url.startsWith(searchPage + "?"));
    if (fromSearch || (valid && !back.hidden &&
        (origin.url === back.href || origin.url.startsWith(back.href + "?")))) {
      history.replaceState({ ...history.state, browseOrigin: origin }, "");
      back.href = origin.url;
      if (fromSearch) {
        back.hidden = false;
        back.textContent = "← Back to results";
      }
      if (shortcut) shortcut.href = origin.url + (fromSearch ? "" : "#collection-query");
    }
  }
  // Retain the paginated catalog as a fallback without JavaScript.
  const catalog = document.querySelector("[data-search-all]");
  if (catalog) catalog.href = catalog.dataset.searchAll;
  const filters = document.getElementById("collection-filters");
  restoreCollection = filters ? initCollection(filters) : null;
  const search = document.getElementById("search-input");
  if (search) await initSearch();
  const results = filters || search;
  if (results && origin?.url === location.href) {
    requestAnimationFrame(() => { if (results.isConnected) window.scrollTo(0, origin.y); });
  }
  if (document.getElementById("downloadBtn")) initDownload();
}

initPage(takeOrigin());

const copyIndex = document.getElementById("copy-index");
if (copyIndex && navigator.clipboard?.writeText) {
  copyIndex.hidden = false;
  let timer;
  copyIndex.addEventListener("click", async () => {
    const url = new URL("index-v1.json", document.baseURI).href;
    try {
      await navigator.clipboard.writeText(url);
      copyIndex.textContent = "URL copied";
      clearTimeout(timer);
      timer = setTimeout(() => { copyIndex.textContent = "Copy index URL"; }, 2000);
    } catch {
      window.prompt("Copy the index URL", url);
    }
  });
}

// History can traverse within this document without an intercepted navigate
// event. In that case the address changes but the previous page stays mounted.
let renderedPath = location.pathname;
window.addEventListener("popstate", () => {
  if (window.navigation?.transition) return;
  if (location.pathname !== renderedPath) {
    location.reload();
    return;
  }
  restoreCollection?.();
});

if (!window.navigation || !("intercept" in NavigateEvent.prototype)) {
  document.addEventListener("click", event => {
    const link = event.target.closest("a[href]:not([target]):not([download])");
    if (!link || link.origin !== location.origin || event.defaultPrevented || event.button ||
        event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const origin = browseOrigin(link);
    if (!origin) return;
    try {
      sessionStorage.setItem(handoffKey, JSON.stringify({
        origin, to: link.href, from: location.href.split("#")[0],
      }));
    } catch { /* Optional context only. */ }
  });
}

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
      && /(?:\/|\.html)$/.test(url.pathname) && (!url.hash || url.hash === "#content" || url.hash === "#collection-query");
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

    const origin = event.sourceElement && browseOrigin(event.sourceElement);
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
        renderedPath = url.pathname;
        if (event.navigationType !== "traverse" && !url.hash) window.scrollTo(0, 0);
        (main.querySelector("[autofocus]") || main.querySelector("#content"))
          .focus({ preventScroll: true });
        // Let the browser restore history scroll once search results have mounted.
        await initPage(origin);
      },
    });
  });
}
