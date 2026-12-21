function renderResult(template, { key, href, title, preview, detail, description }) {
  const node = template.cloneNode(true);
  node.removeAttribute("id");
  node.style.display = "";
  const link = node.querySelector(".search-link");
  const heading = node.querySelector(".search-title");
  const caption = document.createElement("small");
  link.href = href;
  heading.textContent = title;
  caption.textContent = detail;
  heading.after(caption);

  const summary = node.querySelector(".search-description") || document.createElement("span");
  summary.className = "search-description";
  summary.textContent = description || "";
  summary.hidden = !description;
  caption.after(summary);

  const icon = document.createElement(preview ? "img" : "span");
  icon.className = "asset-icon";
  if (preview) {
    icon.alt = "";
    icon.loading = "lazy";
    icon.src = preview;
  } else {
    icon.classList.add("asset-initial");
    const hue = new TextEncoder().encode(key).reduce((h, byte) => (31 * h + byte) % 360, 0);
    icon.style.setProperty("--hue", hue);
    icon.setAttribute("aria-hidden", "true");
    icon.textContent = Array.from(title.trim())[0] || "?";
  }
  link.prepend(icon);
  return node;
}

// Keep the last query in this tab, local to the hosted registry.
const searchPage = new URL("search.html", document.baseURI).href;
export function lastSearch() {
  const url = new URL(searchPage);
  try {
    url.search = sessionStorage.getItem(searchPage) || "";
  } catch { /* The URL still restores filters if session storage is disabled. */ }
  return url.href;
}

export async function initSearch() {
  const searchPath = location.pathname;
  const params = new URLSearchParams(window.location.search);
  const resultsSection = document.getElementById("search-results");
  const statusEl = document.getElementById("search-status");
  const listEl = document.getElementById("search-list");
  const template = document.getElementById("search-item-template");
  const emptySection = document.getElementById("search-empty");

  const hasParams = params.has("assets") || params.has("authors");
  const sort = document.getElementById("search-sort");
  if (sort) {
    sort.value = ["reverse", "author"].includes(params.get("sort")) ? params.get("sort") : "name";
    sort.addEventListener("change", performSearch);
  }
  const assets = !hasParams || params.get("assets") === "on";
  const authors = !hasParams || params.get("authors") === "on";
  let scope = assets === authors ? "all" : assets ? "assets" : "authors";
  const buttons = document.querySelectorAll("[data-results]");
  for (const button of buttons) {
    button.addEventListener("click", () => {
      scope = button.dataset.results;
      performSearch();
    });
  }

  const categories = new Map();
  const modes = ["include", "exclude"];
  for (const mode of modes) {
    for (const name of params.getAll(mode + "_category")) categories.set(name, mode);
  }

  // Keep the same buttons mounted so toggling a filter preserves keyboard focus.
  const categoryList = document.getElementById("search-categories");
  function categoryControl(name) {
    const group = document.createElement("div");
    group.className = "category-toggle";
    group.dataset.category = name;
    for (const mode of modes) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "btn secondary";
      button.dataset.mode = mode;
      button.textContent = mode === "include" ? name : "−";
      button.title = (mode === "include" ? "Include " : "Exclude ") + name;
      button.setAttribute("aria-label", button.title);
      button.addEventListener("click", () => {
        if (categories.get(name) === mode) categories.delete(name);
        else categories.set(name, mode);
        updateFilters();
      });
      group.append(button);
    }
    return group;
  }

  // keep form inputs filled after submit
  const searchInput = document.getElementById("search-input");
  const fallback = document.getElementById("search-fallback");
  if (fallback) fallback.hidden = true;
  if (searchInput.form) searchInput.form.hidden = false;
  resultsSection.hidden = false;
  if (searchInput.autofocus) searchInput.focus({ preventScroll: true });
  const advanced = document.getElementById("search-advanced");
  const collection = document.getElementById("search-collection");
  const type = document.getElementById("search-type");
  const authorFilter = document.getElementById("search-author");
  const fields = [collection, type, authorFilter].filter(Boolean);
  if (collection) {
    collection.value = params.get("collection") || "";
    if (!collection.value) collection.value = "";
  }
  advanced.open = params.get("advanced") === "1";
  advanced.addEventListener("toggle", updateFilters);

  let collections = {};
  function updateTypes(selected) {
    if (!type) return;
    const types = Object.entries(collections[collection.value]?.types || {});
    type.replaceChildren(new Option("All types", ""));
    for (const [id, kind] of types) type.add(new Option(kind.name, id));
    type.value = types.length > 1 && types.some(([id]) => id === selected) ? selected : "";
    document.getElementById("search-type-field").hidden = types.length < 2;
  }

  for (const field of fields) {
    field.addEventListener("change", () => {
      if (field === collection) updateTypes(type.value);
      updateFilters();
    });
  }

  let searchTimer;
  searchInput.value = params.get("q") || "";
  searchInput.form?.addEventListener("submit", (event) => {
    event.preventDefault();
    window.clearTimeout(searchTimer);
    performSearch();
  });
  searchInput.addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(performSearch, 120);
  });

  const active = document.getElementById("search-active");
  const clear = document.getElementById("search-clear");
  const filterLabel = advanced.querySelector("summary");
  function addChip(label, onRemove) {
    const remove = document.createElement("button");
    remove.type = "button";
    remove.className = "btn secondary";
    remove.textContent = label + " ×";
    remove.setAttribute("aria-label", "Remove filter: " + label);
    remove.addEventListener("click", () => {
      onRemove();
      updateFilters();
      (active.hidden ? filterLabel : active.firstElementChild).focus();
    });
    clear.before(remove);
  }

  function matchesCollection(item) {
    return (!collection?.value || item.collection === collection.value) &&
      (!type?.value || item.type === type.value);
  }

  function updateFilters() {
    if (!assetsData) return;
    const available = new Set(assetsData.filter(matchesCollection).flatMap(item => item.categories || []));
    document.getElementById("search-filters").hidden = !available.size;
    for (const group of categoryList.children) {
      const name = group.dataset.category;
      group.hidden = !available.has(name);
      for (const button of group.children) {
        button.setAttribute("aria-pressed", String(categories.get(name) === button.dataset.mode));
      }
    }

    active.replaceChildren(clear);
    for (const select of fields) {
      if (advanced.open || !select.value) continue;
      addChip(select.selectedOptions[0].textContent, () => {
        select.value = "";
        if (select === collection) updateTypes("");
      });
    }
    for (const [name, mode] of categories) {
      if (advanced.open && available.has(name)) continue;
      const label = (mode === "exclude" ? "Exclude " : "Include ") + name;
      addChip(label, () => categories.delete(name));
    }
    active.hidden = !categories.size && !fields.some(field => field.value);
    performSearch();
  }

  clear.addEventListener("click", () => {
    for (const select of fields) select.value = "";
    categories.clear();
    updateTypes("");
    updateFilters();
    filterLabel.focus();
  });

  let assetsData;
  let authorsData = [];

  function performSearch() {
    if (!assetsData || !searchInput.isConnected || location.pathname !== searchPath) return;
    const query = searchInput.value.trim().toLowerCase();
    const words = query.split(/\s+/);
    const includeAssets = scope !== "authors";
    const includeAuthors = scope !== "assets";
    for (const button of buttons) {
      button.setAttribute("aria-pressed", String(button.dataset.results === scope));
    }
    const includedCategories = [];
    const excludedCategories = [];
    for (const [name, mode] of categories) {
      (mode === "include" ? includedCategories : excludedCategories).push(name);
    }

    const restricted = fields.some(field => field.value) || includedCategories.length || excludedCategories.length;

    // Update URL
    const url = new URL(window.location);
    for (const field of fields) {
      if (field.value) url.searchParams.set(field.name, field.value);
      else url.searchParams.delete(field.name);
    }
    if (advanced.open) url.searchParams.set("advanced", "1");
    else url.searchParams.delete("advanced");
    if (sort?.value === "reverse") url.searchParams.set("sort", "reverse");
    else if (sort?.value === "author") url.searchParams.set("sort", "author");
    else url.searchParams.delete("sort");
    if (query) url.searchParams.set("q", searchInput.value.trim());
    else url.searchParams.delete("q");
    url.searchParams.set("assets", includeAssets ? "on" : "off");
    url.searchParams.set("authors", includeAuthors ? "on" : "off");
    url.searchParams.delete("include_category");
    url.searchParams.delete("exclude_category");
    includedCategories.forEach((c) =>
      url.searchParams.append("include_category", c)
    );
    excludedCategories.forEach((c) =>
      url.searchParams.append("exclude_category", c)
    );
    if (url.href !== location.href) history.replaceState(history.state, "", url);
    try {
      sessionStorage.setItem(searchPage, url.search);
    } catch { /* Search remains shareable via the URL. */ }
    // Relative fragments normally resolve against the library's <base> URL.
    const skip = document.querySelector(".skip-link");
    if (skip) skip.href = url.pathname + url.search + "#content";

    if (emptySection) emptySection.hidden = true;
    resultsSection.hidden = false;

    // Category restrictions select eligible authors before the text query
    // is applied independently to asset metadata and author profiles.
    const eligible = restricted ? assetsData.filter(item => {
      if (!matchesCollection(item)) return false;
      if (authorFilter.value && item.author !== authorFilter.value) return false;
      const categories = item.categories || [];
      return !excludedCategories.some(cat => categories.includes(cat)) &&
        (!includedCategories.length || includedCategories.some(cat => categories.includes(cat)));
    }) : assetsData;
    const matchesText = fields => {
      const text = fields.join(" ").toLowerCase();
      return words.every(word => text.includes(word));
    };
    const assetMatches = includeAssets ? eligible.filter(item => !query || matchesText([
      item.id, item.collection, item.type, item.collectionName, item.typeName, item.name,
      item.display_name, item.license, item.summary, item.description, `@${item.author}`, ...(item.categories || []),
    ])) : [];
    const matchingAuthors = includeAuthors && (collection?.value || includedCategories.length || excludedCategories.length) ? new Set(eligible.map(item => item.author)) : null;
    const authorMatches = includeAuthors ? authorsData.filter(author =>
      (!matchingAuthors || matchingAuthors.has(author.name)) &&
      (!authorFilter.value || authorFilter.value === author.name) &&
      (!query || matchesText([`@${author.name}`, author.display_name, author.description]))
    ) : [];

    const direction = sort?.value === "reverse" ? -1 : 1;
    const compare = (a, b) => direction * (a.display_name || a.name)
      .localeCompare(b.display_name || b.name);
    assetMatches.sort((a, b) => (sort?.value === "author" && a.author.localeCompare(b.author)) || compare(a, b));
    authorMatches.sort(compare);

    statusEl.textContent = "";
    statusEl.style.display = "none";
    listEl.innerHTML = "";

    function groupHeading(text) {
      if (!assetMatches.length || !authorMatches.length) return;
      const heading = document.createElement("li");
      heading.className = "h3 bold";
      heading.textContent = text;
      listEl.appendChild(heading);
    }

    groupHeading("Assets");
    for (const item of assetMatches) {
      listEl.append(renderResult(template, {
        key: item.id,
        href: encodeURIComponent(item.author) + "/" + encodeURIComponent(item.name) + "/",
        title: item.display_name || item.name,
        detail: [item.collectionName, item.typeName, `@${item.author}`, item.current_version.name].filter(Boolean).join(" · "),
        description: item.summary,
        preview: item.thumbnail?.url || item.previews?.[0]?.url,
      }));
    }

    groupHeading("Authors");
    for (const author of authorMatches) {
      listEl.append(renderResult(template, {
        key: author.name,
        href: encodeURIComponent(author.name) + "/",
        title: author.display_name || author.name,
        detail: `@${author.name}`,
        description: author.description,
        preview: author.avatar?.url,
      }));
    }

    const resultCount = assetMatches.length + authorMatches.length;
    if (!resultCount) {
      resultsSection.hidden = true;
      if (emptySection) emptySection.hidden = false;
    } else {
      statusEl.textContent = `${resultCount} ${resultCount === 1 ? "result" : "results"}`;
      statusEl.style.display = "block";
    }
  }

  const recovery = document.getElementById("search-recovery");
  const retry = document.getElementById("search-retry");
  retry?.addEventListener("click", () => {
    searchInput.focus();
    loadIndex();
  });
  async function loadIndex() {
    if (recovery) recovery.hidden = true;
    statusEl.textContent = "Loading…";
    try {
      // Revalidate the browser's cached index with ETag or Last-Modified.
      const res = await fetch("index-v1.json", { cache: "no-cache" });
      if (!res.ok) throw new Error(`The registry returned HTTP ${res.status}.`);
      const data = await res.json();
      if (!searchInput.isConnected) return;
      collections = data.collections || {};
      updateTypes(params.get("type"));
      assetsData = (data.assets || []).map(item => {
        const collection = data.collections?.[item.collection];
        return {
          ...item,
          collectionName: collection?.name,
          typeName: collection?.types?.[item.type]?.name,
        };
      });
      authorsData = data.authors || [];
      for (const author of authorsData) {
        const label = author.display_name ? `${author.display_name} (@${author.name})` : `@${author.name}`;
        authorFilter.add(new Option(label, author.name));
      }
      authorFilter.value = params.get("author") || "";
      if (!authorFilter.value) authorFilter.value = "";

      const allCategories = new Set(assetsData.flatMap(item => item.categories || []));
      categoryList.replaceChildren(...[...allCategories].sort().map(categoryControl));
      for (const name of categories.keys()) {
        if (!allCategories.has(name)) categories.delete(name);
      }
      updateFilters();
    } catch (err) {
      console.error(err);
      if (recovery) recovery.hidden = false;
      resultsSection.hidden = false;
      statusEl.style.display = "block";
      statusEl.textContent = "The registry could not be loaded.";
    }
  }
  return loadIndex();
}
