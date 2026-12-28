# The overview on Continuous UI

[The page](https://grenudi.github.io/one-overview/near/) shows every thing we make, in its group, and says more of a thing the nearer one comes. It is
[Continuous UI](https://github.com/chuanqisun/continuous-ui) by Sun Chuanqi (MIT), used as it is: its canvas, layouts, movement, sound, and its
hands before a camera. Only its demo's records are out, and our rows are in.

| Here | What it is |
|---|---|
| `upstream/` | their files at commit `ca7d51f7e3e6ccf1bd7acbe46ed9809b284e2996`, untouched; left out are the demo's pictures, the soundboard page and the deploy workflow |
| `ours.patch` | every change of ours |
| `build.nix` | makes the page: only the packages of the lock file, by checksum, none of their install scripts run, no network while building |
| `notices.txt` | the head of the page's `licences.txt`, which the build completes with each licence's text |

The rows are not in here. `web/renders/continuous.rkt` writes them to `docs/near/things.json` with all other pages, and the page reads that
file when it opens, so a changed row needs no build; `src/things.rs` declares its shape and holds it to `schema/things.schema.json`. How things stand now it reads from the branch `now`; if that cannot be read, it says so.

**What the page fetches**: its own files, and `now.json` from GitHub; a line at its head forbids the browser anything else. That line matters: the
library that reads hands (MediaPipe) reports counts and timings of its use to Google every minute, never pictures, and here that report is refused.
The hand model is served from here and not from Google. The camera
is asked for only when a visitor turns hands on, and its pictures stay in the page. Sound starts at the first touch; the button at the bottom, or `M`, turns it off.

**To build**, on a machine with Nix: `make near`. It writes `docs/near/`, about 23 MB, nearly all of it what reads hands; a visitor loads that part only when hands are turned on.

**To take a newer version of theirs**: put its files in `upstream/`, name the commit here, and build. Where `ours.patch` no longer
fits, the build stops and says where; the two checksums in `build.nix` change when the lock file or the model does.
