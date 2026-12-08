# Interface sweep

What a build checks, in `crates/parlo-cli/web/test/`:

- `contrast.test.mjs` reads `tokens.css` and fails when ink, muted ink, accent or danger drops under 4.5:1 against the canvas, in the light and the dark palette, or when primary ink drops under 7:1.
- `shortcuts.test.mjs` compares the shortcut sheet with the parts: every global key the sheet lists is handled, and every handled global key is listed.
- `assets.test.mjs` fails when a part is not in one of the bundles.
- `format.test.mjs` covers escaping, byte sizes, durations, word counts and the local day boundary.

Blocked, and not covered by any check: each route rendered at two widths, a keyboard-only walk through the running window, the focus order after the app moves focus itself, and the console error count. Pages are built at runtime from `src/parts`, so no source string can prove where a route lands. Each check needs a browser that runs the page, and this repository has no browser driver, no Playwright or WebDriver dependency, and CI installs none.

What a person can do by hand, until a driver exists: open `parlo app`, visit `#read`, `#speak`, `#voices`, `#library`, `#settings` and each Settings tab at a window width and at a narrow width, press `Tab` from the top of each page without touching the mouse, and read the developer console. A route that cannot be reached with `Tab`, a focus ring that is invisible, or a console error is a bug worth an issue.
