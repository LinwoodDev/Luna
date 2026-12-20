function renderCategories(allCategories, included, excluded, onUpdate) {
  const container = document.getElementById("search-categories");
  if (!container) return;

  container.replaceChildren();
  for (const category of allCategories) {
    const row = document.createElement("label");
    row.className = "row align-center justify-between gap-sm";
    row.textContent = category;
    const select = document.createElement("select");
    select.dataset.category = category;
    select.add(new Option("Any", ""));
    select.add(new Option("Include", "include"));
    select.add(new Option("Exclude", "exclude"));
    select.value = excluded.includes(category) ? "exclude"
      : included.includes(category) ? "include" : "";
    select.addEventListener("change", onUpdate);
    row.append(select);
    container.append(row);
  }

  const filtersEl = document.getElementById("search-filters");
  if (filtersEl) {
    filtersEl.hidden = false;
  }
}

function populateResult(node, href, title, description) {
  const link = node.querySelector(".search-link");
  const titleElement = node.querySelector(".search-title");
  if (!link || !titleElement) return false;

  link.href = href;
  titleElement.textContent = title;

  let descriptionElement = node.querySelector(".search-description");
  if (!descriptionElement && description) {
    descriptionElement = document.createElement("span");
    descriptionElement.className = "search-description";
    titleElement.parentElement?.appendChild(descriptionElement);
  }
  if (descriptionElement) {
    descriptionElement.textContent = description;
    descriptionElement.hidden = !description;
  }
  return true;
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
    sort.value = params.get("sort") === "reverse" ? "reverse" : "name";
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

  const includedCategories = params.getAll("include_category");
  const excludedCategories = params.getAll("exclude_category");

  // keep form inputs filled after submit
  const searchInput = document.getElementById("search-input");
  let searchTimer;
  const scheduleSearch = () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(performSearch, 120);
  };

  if (searchInput) {
    searchInput.value = params.get("q") || "";
    searchInput.form?.addEventListener("submit", (event) => {
      event.preventDefault();
      performSearch();
    });
    searchInput.addEventListener("input", scheduleSearch);
  }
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
    for (const link of document.querySelectorAll("#search-collections a")) {
      const target = new URL(link.href);
      if (query) target.searchParams.set("q", searchInput.value.trim());
      else target.searchParams.delete("q");
      link.href = target.href;
    }

    const includedCategories = [];
    const excludedCategories = [];
    for (const select of document.querySelectorAll("#search-categories select")) {
      if (select.value === "include") includedCategories.push(select.dataset.category);
      if (select.value === "exclude") excludedCategories.push(select.dataset.category);
    }

    const filterLabel = document.getElementById("search-filters")?.closest("details")?.querySelector("summary");
    const count = includedCategories.length + excludedCategories.length;
    if (filterLabel) filterLabel.textContent = count ? `Category filters (${count})` : "Category filters";

    // Update URL
    const url = new URL(window.location);
    if (sort?.value === "reverse") url.searchParams.set("sort", "reverse");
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
    // Relative fragments normally resolve against the library's <base> URL.
    const skip = document.querySelector(".skip-link");
    if (skip) skip.href = url.pathname + url.search + "#content";

    if (emptySection) emptySection.hidden = true;
    resultsSection.hidden = false;

    const assetMatches = assetsData.filter((item) => {
      const itemCats = item.categories || [];

      if (excludedCategories.some((cat) => itemCats.includes(cat))) {
        return false;
      }

      if (includedCategories.length > 0) {
        if (!includedCategories.some((cat) => itemCats.includes(cat))) {
          return false;
        }
      }

      if (!query) return true;

      const hay = [item.id, item.collection, item.type, item.collectionName, item.typeName, item.name, item.display_name, item.license, item.summary, item.description, ...itemCats]
        .join(" ")
        .toLowerCase();
      return words.every(word => hay.includes(word));
    });

    const matchingAuthors = new Set(assetMatches.map((item) => item.author));
    const authorMatches = authorsData.filter((author) => {
      if (count && !matchingAuthors.has(author.name)) return false;
      if (!query) return true;
      return [author.name, author.display_name || "", author.description || ""]
        .join(" ")
        .toLowerCase()
        .includes(query);
    });

    const direction = sort?.value === "reverse" ? -1 : 1;
    const compare = (a, b) => direction * (a.display_name || a.name)
      .localeCompare(b.display_name || b.name);
    assetMatches.sort(compare);
    authorMatches.sort(compare);

    statusEl.textContent = "";
    statusEl.style.display = "none";
    listEl.innerHTML = "";

    if (includeAssets && assetMatches.length) {
      const heading = document.createElement("li");
      heading.className = "h3 bold";
      heading.textContent = "Assets";
      listEl.appendChild(heading);
      assetMatches.forEach((item) => {
        const node = template.cloneNode(true);
        node.id = "";
        node.style.display = "";
        const href =
          encodeURIComponent(item.author || "unknown") +
          "/" +
          encodeURIComponent(item.name) + "/";
        if (populateResult(node, href, item.display_name || item.name, item.summary || "")) {
          const detail = document.createElement("small");
          detail.textContent = [item.collectionName, item.typeName, `@${item.author}`, item.current_version.name].filter(Boolean).join(" · ");
          node.querySelector(".search-title").after(detail);
          const preview = item.thumbnail?.url || item.previews?.[0]?.url;
          const icon = document.createElement(preview ? "img" : "span");
          icon.className = "asset-icon";
          if (preview) {
            icon.alt = "";
            icon.loading = "lazy";
            icon.src = preview;
          } else {
            icon.classList.add("asset-initial");
            const hue = new TextEncoder().encode(item.id).reduce((h, byte) => (31 * h + byte) % 360, 0);
            icon.style.setProperty("--hue", hue);
            icon.setAttribute("aria-hidden", "true");
            icon.textContent = Array.from((item.display_name || item.name).trim())[0] || "?";
          }
          node.querySelector(".search-link").prepend(icon);
          listEl.appendChild(node);
        }
      });
    }

    if (includeAuthors && authorMatches.length) {
      const heading = document.createElement("li");
      heading.className = "h3 bold";
      heading.textContent = "Authors";
      listEl.appendChild(heading);
      authorMatches.forEach((author) => {
        const node = template.cloneNode(true);
        node.id = "";
        node.style.display = "";
        if (populateResult(
          node,
          encodeURIComponent(author.name) + "/",
          author.display_name || author.name,
          author.description || `@${author.name}`,
        )) {
          listEl.appendChild(node);
        }
      });
    }

    const hasResults = (includeAssets && assetMatches.length > 0) || (includeAuthors && authorMatches.length > 0);

    if (!hasResults) {
      resultsSection.hidden = true;
      if (emptySection) emptySection.hidden = false;
    } else {
      const resultCount =
        (includeAssets ? assetMatches.length : 0) +
        (includeAuthors ? authorMatches.length : 0);
      statusEl.textContent = `${resultCount} ${resultCount === 1 ? "result" : "results"}`;
      statusEl.style.display = "block";
    }
  }

  try {
    // Revalidate the browser's cached index with ETag or Last-Modified.
    const res = await fetch("index-v1.json", { cache: "no-cache" });
    if (!res.ok) throw new Error(`The registry returned HTTP ${res.status}.`);
    const data = await res.json();
    if (!searchInput.isConnected) return;
    assetsData = (data.assets || []).map(item => {
      const collection = data.collections?.[item.collection];
      return {
        ...item,
        collectionName: collection?.name,
        typeName: collection?.types?.[item.type]?.name,
      };
    });
    authorsData = data.authors || [];

    // Extract all unique categories
    const allCategories = new Set();
    assetsData.forEach((asset) => {
      if (asset.categories) {
        asset.categories.forEach((c) => allCategories.add(c));
      }
    });
    if (includedCategories.length || excludedCategories.length) {
      const details = document.getElementById("search-filters")?.closest("details");
      if (details) details.open = true;
    }
    renderCategories(
      Array.from(allCategories).sort(),
      includedCategories,
      excludedCategories,
      performSearch
    );

    performSearch();
  } catch (err) {
    console.error(err);
    resultsSection.hidden = false;
    statusEl.style.display = "block";
    statusEl.textContent = "The registry could not be loaded. Please try again.";
  }
}
