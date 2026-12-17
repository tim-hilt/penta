/**
 * Opens the Web Link the click `event` landed on (an element with its page in
 * `data-href`) in a new tab. True if there was one, and then the click is
 * handled: the page's default and anything else listening are not wanted.
 */
export function openWebLink(event: MouseEvent): boolean {
  const href = (event.target as Element).closest<HTMLElement>("a[data-href]")?.dataset.href;
  if (!href) return false;
  event.preventDefault();
  window.open(href, "_blank", "noopener,noreferrer");
  return true;
}
