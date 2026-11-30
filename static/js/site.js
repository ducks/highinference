(() => {
  const root = document.documentElement;
  let saved;
  try { saved = localStorage.getItem('hi-theme'); } catch (_) {}
  root.dataset.theme = saved || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
  document.querySelector('.theme-toggle')?.addEventListener('click', () => {
    root.dataset.theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem('hi-theme', root.dataset.theme); } catch (_) {}
  });
  // HTMX history restoration can restore cached HTML: keep visible controls in sync.
  function syncFilters() {
    const form = document.querySelector('.filters');
    if (!form) return;
    const query = new URLSearchParams(location.search);
    for (const input of form.elements) {
      if (input.name) input.value = query.get(input.name) || (input.name === 'sort' ? 'name' : '');
    }
  }
  document.addEventListener('htmx:historyRestore', syncFilters);
  document.addEventListener('htmx:responseError', () => {
    const results = document.getElementById('results');
    if (results) { const p = document.createElement('p'); p.setAttribute('role', 'alert'); p.textContent = 'Could not update the collection. Check your filters and try again.'; results.prepend(p); }
  });
})();

// Track production pages and completed directory updates, including active filters.
if (location.origin === 'https://highinference.dev') {
  function analyticsPath() {
    const query = new URLSearchParams(location.search);
    // Empty controls and the default sort describe the same results as /strains.
    for (const [key, value] of [...query]) {
      if (!value || (key === 'sort' && value === 'name')) query.delete(key);
    }
    query.sort();
    const search = query.toString();
    return location.pathname + (search ? '?' + search : '');
  }

  let lastPath = analyticsPath();
  const pending = [];
  // Override the canonical URL so direct visits retain their search/filter query.
  window.goatcounter = { path: lastPath };
  function count(path) {
    if (typeof window.goatcounter?.count === 'function') {
      window.goatcounter.count({ path, title: document.title });
    } else {
      pending.push(path);
    }
  }
  document.addEventListener('htmx:afterSwap', (event) => {
    if (event.detail.target?.id !== 'results' || location.pathname !== '/strains') return;
    const path = analyticsPath();
    if (path === lastPath) return;
    lastPath = path;
    count(path);
  });
  document.addEventListener('htmx:historyRestore', () => {
    const path = analyticsPath();
    if (path === lastPath) return;
    lastPath = path;
    count(path);
  });

  const analytics = document.createElement('script');
  analytics.async = true;
  analytics.src = 'https://stats.highinference.dev/count.js';
  analytics.dataset.goatcounter = 'https://stats.highinference.dev/count';
  analytics.addEventListener('load', () => {
    for (const path of pending.splice(0)) count(path);
  });
  document.head.appendChild(analytics);
}
