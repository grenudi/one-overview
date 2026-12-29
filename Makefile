# The checks every change passes, declared once for land and for GitHub's workflow: the program's own, then every row and
# every rule, the data canonical, the pages exactly what the rows write. tad, ikb and rhizoid are the pinned
# ones (bin/install-*.sh), kept under the cache, one folder per pin.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/one-overview/tools/$(shell cat bin/install-*.sh | sha256sum | cut -c1-16)
export PATH := $(TOOLS):$(PATH)

.PHONY: land-check frozen code rings data web web-pages gather missed pages now
land-check: frozen code data web

# docs/discarded-archived-fruitless-chuanqisun-tryout is archived and stays, to the byte, as it was then
TRYOUT := ec8ae6ce0cf813480cfb04290bea843fe4b0407e
frozen:
	@test "$$(git rev-parse HEAD:docs/discarded-archived-fruitless-chuanqisun-tryout)" = $(TRYOUT) && test -z "$$(git status --porcelain docs/discarded-archived-fruitless-chuanqisun-tryout)" || \
		{ echo "discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it (docs/discarded-archived-fruitless-chuanqisun-tryout has changed: put it back as main has it)"; exit 1; }

code:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked

# the rings, a workspace of its own (rings/README.md): not part of land-check, so that its graphics libraries never hold a change of
# the rows; .github/workflows/rings.yml runs it for each change in rings/
rings:
	cd rings && cargo fmt --check
	cd rings && cargo clippy --locked --all-targets -- -D warnings
	cd rings && cargo test --locked --release

data: pages
	tad check
	@test -z "$$(git status --porcelain)" || { git status --short; echo "the data, the .sql or the pages are not what tad and ikb write: run make pages, and commit"; exit 1; }

pages: $(TOOLS)/tad $(TOOLS)/ikb
	tad engine >/dev/null
	tad fmt && tad canon && ikb compose

# the web of relations: its layers hold, and docs/web/ is what the rows write
web: $(TOOLS)/tad
	raco make web/main.rkt web/tests/*.rkt
	raco test -q -j 4 web/tests
	tad engine >/dev/null
	racket web/main.rkt check

web-pages: $(TOOLS)/tad
	tad engine >/dev/null
	racket web/main.rkt write

# what the homes say now, read from GitHub, and the pages written from it
gather: $(TOOLS)/tad $(TOOLS)/ikb $(TOOLS)/rhizoid
	cargo run --locked --quiet -- gather
	$(MAKE) pages web-pages

# what the overview misses: fails when a public repository is on no page, a home is gone, or a home says something else
missed: $(TOOLS)/rhizoid
	cargo run --locked --quiet -- check

# where each place stands now, read from each base and from GitHub: the rows (data/now_*.json, checked) and what is drawn
# from them, into NOW. The scheduled job puts NOW on the branch `now`, where the pages read it.
NOW := target/now
now: $(TOOLS)/tad
	tad engine >/dev/null
	rm -rf $(NOW)
	cargo run --locked --quiet -- now
	tad check && tad canon
	racket web/main.rkt now $(NOW)
	mkdir -p $(NOW)/data && cp data/now_places.json data/now_facts.json $(NOW)/data/

$(TOOLS)/tad:
	TAD_DEST=$(TOOLS) sh bin/install-tad.sh
$(TOOLS)/ikb:
	IKB_DEST=$(TOOLS) XDG_DATA_HOME=$(TOOLS)/share XDG_CONFIG_HOME=$(TOOLS)/config sh bin/install-ikb.sh
$(TOOLS)/rhizoid:
	RHIZOID_DEST=$(TOOLS) sh bin/install-rhizoid.sh
