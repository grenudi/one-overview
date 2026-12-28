discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it

# discarded-archived-fruitless-chuanqisun-tryout

What we make, shown on [Continuous UI](https://github.com/chuanqisun/continuous-ui) by Sun Chuanqi (MIT): a card says more the nearer one comes. It was
made and archived on 28 December 2026. It works as intended, but it helps nobody see or do more of what we have than
[the living map](https://grenudi.github.io/one-overview/) does, so it is not worth keeping up (`tad q row --id 2026-12-28-discarded-archived-fruitless-chuanqisun-tryout`).

**[View it](https://grenudi.github.io/one-overview/discarded-archived-fruitless-chuanqisun-tryout/)**. Its rows, and how each place stands, stay those of that day.

Nothing builds, tests or updates this folder, and `make land-check` refuses any change to it. The living render is `web/`, in Racket.

| Here | What it is |
|---|---|
| `index.html`, `assets/`, `mediapipe/`, `things.json` | the page as built, with the mark put on it by hand afterwards |
| `licences.txt` | the licences of all that is in the built page |
| `made-from/upstream/` | Continuous UI at commit `ca7d51f7e3e6ccf1bd7acbe46ed9809b284e2996`, untouched, with its `LICENSE`; without its demo's pictures, soundboard page and deploy workflow |
| `made-from/ours.patch`, `build.nix`, `notices.txt` | our changes to it, and what built the page |
| `made-from/continuous.rkt`, `groups-in-columns.rkt`, `continuous-test.rkt` | what wrote its rows from the web; they stood in `web/renders`, `web/layout` and `web/tests` |
| `made-from/things.rs`, `things.schema.json` | the shape of those rows |

The camera is asked for only when hands are turned on, and its pictures stay in the page; the page may fetch only its own files and GitHub's.
