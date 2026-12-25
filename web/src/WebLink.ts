/**
 * Opens the Web Link the click `event` landed on (an element with its page in
 * `data-href`) in a new tab. True if there was one, and then the click is
 * handled: the page's default and anything else listening are not wanted.
 */
export function openWebLink(event: MouseEvent): boolean {
  const href = (event.target as Element).closest<HTMLElement>("a[data-href]")?.dataset.href;
  if (!href) return false;
  event.preventDefault();
  if (!runsScript(href)) window.open(href, "_blank", "noopener,noreferrer");
  return true;
}

/** Links come with downloaded Articles and Synced files: one must never run a script here. */
function runsScript(href: string): boolean {
  // `URL` reads the scheme as the browser does, whatever the spelling.
  const scheme = URL.parse(href, location.href)?.protocol;
  return scheme === "javascript:" || scheme === "data:" || scheme === "vbscript:";
}
