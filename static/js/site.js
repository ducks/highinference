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

// Track production page loads only; HTMX filter swaps are not new page views.
if (location.origin === 'https://highinference.dev') {
  const analytics = document.createElement('script');
  analytics.async = true;
  analytics.src = 'https://stats.highinference.dev/count.js';
  analytics.dataset.goatcounter = 'https://stats.highinference.dev/count';
  document.head.appendChild(analytics);
}
