# A fresh install

What was proven on a copy of the binary that lived outside the repository, started
from `C:\` with an empty `parlo-data`, and what still needs a person.

## Proven

- **Engines are found beside the program.** `PARLO_CASCADE_DIR` wins; otherwise
  `models::cascade_dir()` looks in the working folder only when it is usable, then
  in the folders above the executable. Started from `C:\` the engine came up from
  `<exe>/engines/cascade`, `/health` answered `{"engine":"cascade"}` and the log
  said which weights were missing instead of "cannot start python in
  engines/cascade". `parlo-data` was created next to the executable, not in the
  working folder.
- **Portable mode keeps its own models.** With `parlo.portable` beside the binary,
  `models_root()` is `<exe>/parlo-data/models`; a dev checkout's models are no
  longer inherited.
- **`models verify` gives a verdict, not an error, on an empty install.** With no
  `parlo-data/models` it prints "nothing installed yet …" and exits 0.
- **`models verify` checks real files.** With the parakeet folder in place it
  recorded four files (639.4 MB) on the first run and on the second said they were
  "exactly as recorded, 4 against the catalogue". The walker follows junctions and
  symlinks without looping, which is what lets a model live outside the data dir.
- **The engine warms up the installed recogniser.** Starting the same fresh install
  a second time, the log said "warm parakeet answered a silent clip" and `/health`
  reported `"stt":"parakeet"`.
- **Home's setup card matches the true state.** With no recogniser the card's first
  row is pending and offers a Download action while Readiness says "not installed";
  with parakeet installed the row is ticked, says Done and the action is hidden.
  The welcome banner and the card no longer appear together: the banner owns the
  first run, the card takes over once a recogniser is on disk.

## Seen, not just measured

The app was opened in the browser and the card looked at: the tick sits on the
first line of its row, pending rows are empty squares (the stylesheet sets
`border-radius: 0 !important` on every element, so squares are the house shape),
the note of a finished row is muted instead of struck through, and the CHECK and
DISPLAY buttons line up with their rows.

## Not demonstrated

- A real download from the network during a first run. The proof used copies of
  the weights and a junction for the model folder; no bytes were fetched from the
  catalogue's URLs.
- A desktop-width view of the two-column Home by eye. The browser panel renders
  463 CSS pixels wide, so the card was looked at in the stacked layout; the
  two-column layout was only checked by measurement (618 px / 458 px columns,
  card in the right rail).
- `models verify` against a corrupted file on a fresh install (the removal path is
  covered by the unit tests, not by this live run).
