# Which ties can be read at the homes, and what changes together

Two measurements of 2026-12-24. The first says for each rule that reads a tie how often it was right on all our public homes. The
second asks lab-tools' history which programs change together, and whether that shows a tie nobody drew. The findings are the rows
`ties-read-at-the-homes` and `together-measured`.

## 1. What each rule catches

Every public home of ours was read whole at its main; each match was looked at.

| Rule | Files | Ties | Wrong | What it misses |
|---|---|---|---|---|
| a script `install-*.sh` that takes a pinned release | 43 | 22, 17 of them to tad | 0 | `check-device-toml.sh` in the three phone bases: another name, and the tag is worked out while it runs |
| `cargo install --git` in a `Makefile` | 4 | 5 | 0 | the same words in a workflow or another script |
| `devicebase.toml` | 3 | 3 | 0 | - |
| a source's list `consumers` | 3 | 22 | 0 | who installs it and is not on the list |
| `version_group` in `release-plz.toml` | 2 | 7 | 0 | a group named for no thing of ours |
| a program's name anywhere in Rust code | - | - | 152 of 168 lines start nothing | not built: the 16 that do give 7 ties, all shown already |

The scripts `install-ikb.sh` are the same file in every base, laid by ideal-knowledge-base (its list `generic`). So the picture says
once that ideal-knowledge-base ships ikb, and not fifteen times that a base installs it.

## 2. What changes together

`changes.awk`, `load.sql` and `pairs.sql` give the numbers again from a clone of lab-tools at c9582349 and the ties in `data/`
(the ties lpoco-lab built with lpoco-health, lpoco-health runs lpoco-host, lpoco-manifest knows lpoco-health, lpoco-host knows lpoco
and lpoco-host knows lpoco-lab came from this measurement and are left out when it is done again).

917 commits. Left out: 454 that release, move a dependency or change nothing but Cargo.lock and CHANGELOG.md; the file Cargo.toml in the rest;
then 6 that touch more than five programs at once. 422 commits that touch a program stay, 113 of them touch two programs or more.

Pairs without a tie that changed together at least twice, and what a person says who looks at the commits and the code:

| Pair | Together | By chance | Of the rarer one's changes | A real hidden tie? |
|---|---|---|---|---|
| lpoco-health, lpoco-lab | 20 | 8.2 | 59 % | yes: the health suite's files are compiled into lpoco-lab |
| lpoco-health, osfact | 5 | 9.2 | 15 % | yes: osfact's tests hold how the health package is packed and started |
| lpoco-health, lpoco-manifest | 4 | 5.0 | 12 % | yes: one writes the settings file, the other reads it |
| lpoco, lpoco-host | 4 | 3.9 | 16 % | yes: the family's list |
| lpoco-health, lpoco-host | 3 | 5.3 | 9 % | yes: the health build asks `lpoco host targets` |
| lpoco, osfact | 3 | 6.8 | 12 % | no: a test of the repository's releases |
| lpoco, lpoco-bringup | 3 | 2.5 | 12 % | no: help texts, tests |
| lpoco, lpoco-health | 3 | 2.0 | 12 % | no: help texts, names |
| lpoco-attended, lpoco-host | 3 | 8.8 | 5 % | no |
| lpoco-bringup, lpoco-host | 2 | 6.7 | 5 % | no |

Five of ten. By chance: how often the two would meet if each commit picked its programs by lot. Only the first pair is clearly above
that; the four other real ones are not, and nothing in the numbers tells them from the false ones. With a usual threshold (five
times together and 30 % of the rarer one's changes) one pair is left, the first. The same question asked of single files (three times
together, 30 %) finds the same pair and no other. Of the 13 pairs that do have a tie, two pass the first of these thresholds.
