# The checks every change passes, declared once for land and for GitHub's workflow: the program's own, then every row and
# every rule, the data canonical, the pages exactly what the rows write. tad and ikb are the pinned ones
# (bin/install-tad.sh, bin/install-ikb.sh), kept under the cache, one folder per pin.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/one-overview/tools/$(shell cat bin/install-tad.sh bin/install-ikb.sh | sha256sum | cut -c1-16)
export PATH := $(TOOLS):$(PATH)

.PHONY: land-check code data web web-pages gather missed pages
land-check: code data web

code:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked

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
gather: $(TOOLS)/tad $(TOOLS)/ikb
	cargo run --locked --quiet -- gather
	$(MAKE) pages web-pages

# what the overview misses: fails when a public repository is on no page, a home is gone, or a home says something else
missed:
	cargo run --locked --quiet -- check

$(TOOLS)/tad:
	TAD_DEST=$(TOOLS) sh bin/install-tad.sh
$(TOOLS)/ikb:
	IKB_DEST=$(TOOLS) XDG_DATA_HOME=$(TOOLS)/share XDG_CONFIG_HOME=$(TOOLS)/config sh bin/install-ikb.sh
