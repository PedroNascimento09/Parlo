# Interface sweep

What a build checks, in `crates/parlo-cli/web/sweep.test.mjs`:

- Every route in `routes.js` lands on a section of `index.html`, and every settings leaf has its own section, so a link cannot point at nothing.
- No positive `tabindex`, so the tab order follows the document instead of a hand-written number.
- The `:focus-visible` rules exist, so a keyboard user can see where they are, and `Escape` is handled.
- Every static button carries visible text or an `aria-label`.
- The contrast of ink, muted ink and accent text against the canvas and the surface, in the light and the dark palette, at 4.5:1 for body text and 7:1 for primary ink.

Blocked, and not covered by any check: each route rendered at two widths, a keyboard-only walk through the running window, the focus order after the app moves focus itself, and the console error count. Each of those needs a browser that runs the page. This repository has no browser driver, no Playwright or WebDriver dependency, and CI installs none, so the sweep stops where the source strings stop instead of claiming a run that did not happen.

What a person can do by hand, until a driver exists: open `parlo app`, visit `#home`, `#meetings`, `#voice`, `#library`, `#insights` and each Settings tab at a window width and at a narrow width, press `Tab` from the top of each page without touching the mouse, and read the developer console. A route that cannot be reached with `Tab`, a focus ring that is invisible, or a console error is a bug worth an issue.
