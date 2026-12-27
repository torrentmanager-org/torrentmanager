document.body.addEventListener('htmx:sseBeforeMessage', (e) => {
  const id = e.detail.type;
  const bar = document.getElementById(`bar-${id}`);
  if (!bar) return;

  const percents = parseFloat(e.detail.data) || 0;
  bar.style.width = percents + '%';
  document.getElementById(`progress-${id}`)?.setAttribute('aria-valuenow', percents);
});
