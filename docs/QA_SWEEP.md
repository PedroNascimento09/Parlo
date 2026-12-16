# Interface sweep

What a build checks, in `crates/parlo-cli/web/test/`:

- `contrast.test.mjs` reads `tokens.css` and fails when ink, muted ink, accent or danger drops under 4.5:1 against the canvas, in the light and the dark palette, or when primary ink drops under 7:1.
- `shortcuts.test.mjs` compares the shortcut sheet with the parts: every global key the sheet lists is handled, and every handled global key is listed.
- `assets.test.mjs` fails when a part is not in one of the bundles.
- `format.test.mjs` covers escaping, byte sizes, durations, word counts and the local day boundary.
- `home.test.mjs`, `mode-switch.test.mjs`, `voice-filter.test.mjs`, `lang-picker.test.mjs`, `read-layout.test.mjs` and `read-tags.test.mjs` cover the home state, mode change prompts, voice filters, language names, paragraph gap limits and the read-aloud tag menu.

`scripts/check-routes.mjs` renders every route in a real browser at two widths. It drives the Chrome or Edge already on the machine over the debugging protocol, so it needs no dependency and no driver install. Start the server with a token, then run it:

```
parlo serve --port 4177 --token check-token
node scripts/check-routes.mjs --url=http://127.0.0.1:4177 --token=check-token
```

For each of the fourteen routes at 1440 and 420 px it fails when the page draws no `h1`, scrolls sideways, shows a failure banner, offers fewer than two elements that can take focus, sends `Tab` to a zero-size element or to fewer than two elements, or logs a console error, an exception, or a response of 400 or more. It exits 1 and names the route and the width. Set `PARLO_BROWSER` when Chrome and Edge are not in their usual place.

Still by hand, because no check covers it: whether the focus ring is visible, the focus order after the app moves focus itself, the Settings tabs (only `#/settings` is checked), and the console of the packaged window. Open `parlo app`, visit each page at a window width and at a narrow width, press `Tab` from the top without touching the mouse, and read the developer console. A route that cannot be reached with `Tab`, a focus ring that is invisible, or a console error is a bug worth an issue.
