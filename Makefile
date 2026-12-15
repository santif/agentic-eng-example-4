SHELL := /bin/bash
.PHONY: configure dependencies assets build check fmt okf-check trace contracts-check extract-check attest up down stop status accounts reset test-e2e test-races test-access test-inline test-reconnect test-storage smoke test-api test-evolution verify-live pilot baseline

configure:
	python3 infra/configure.py

dependencies: node_modules/.shop-ready
node_modules/.shop-ready: package.json package-lock.json
	npm ci --no-fund --no-audit
	touch $@

assets: dependencies
	npm run build
build: assets
	cargo build --locked -j 5 -p app
fmt: dependencies
	cargo fmt --all
	node_modules/.bin/prettier --write app/public/assets/shop.css app/resources/js/*.js infra/*.mjs tests/*.mjs package.json
okf-check:
	cargo run --quiet --locked -p specctl -- kb
trace:
	python3 kit/check.py trace
contracts-check: dependencies
	node tests/contracts.mjs
	python3 tests/scenarios.py
extract-check:
	python3 kit/check.py extract
attest: okf-check trace
	python3 kit/check.py attest
check: assets okf-check trace contracts-check decisions
	for file in app/resources/js/*.js infra/*.mjs tests/*.mjs; do node --check "$$file" || exit 1; done
	cargo fmt --all --check
	cargo clippy -j 5 --workspace --locked --all-targets -- -D warnings
	cargo test --workspace --locked
	python3 tests/drift.py
	python3 tests/contract-drift.py
	@if test -f tests/evolution-fixture.py; then python3 tests/evolution-fixture.py --check; fi
	node_modules/.bin/prettier --check app/public/assets/shop.css app/resources/js/*.js infra/*.mjs tests/*.mjs package.json
	$(MAKE) extract-check
up: configure build
	infra/control stop
	infra/control up
baseline:
	PILOT=off $(MAKE) up
pilot:
	PILOT=on $(MAKE) up
stop:
	infra/control stop
down:
	infra/control down
status:
	docker compose ps
	infra/run delivery:inspect
	infra/control status
accounts: configure
	@echo 'Customers olive and sage, merchant mira, pickers finn and robin, all roles alex'
	@grep '^DEMO_SECRET=' .env
reset:
	infra/control stop
	docker compose down -v
	$(MAKE) up
test-e2e: dependencies
	node_modules/.bin/playwright install chromium --only-shell
	node tests/journey.mjs
test-evolution: dependencies
	node tests/evolution.mjs
test-storage: dependencies
	node tests/storage.mjs
	source infra/env.sh test && cargo test --locked -p sales-infra -p fulfillment-infra -- --ignored
test-reconnect: dependencies
	node tests/reconnect.mjs
test-inline: dependencies
	node tests/inline.mjs
test-access: dependencies
	LONG_ACCESS=1 node tests/access.mjs
smoke: dependencies
	bash tests/environment.sh
	node_modules/.bin/playwright install chromium --only-shell
	node tests/smoke.mjs
test-api: dependencies
	LONG_API=1 node tests/pkce.mjs
test-races: dependencies
	source infra/env.sh test && cargo test --locked -p app --test deadlines -- --ignored --nocapture
	node tests/recovery.mjs
	node tests/workflow.mjs
verify-live:
	python3 tests/packet.py begin
	$(MAKE) baseline
	$(MAKE) smoke
	$(MAKE) test-boundaries
	$(MAKE) test-lifetimes
	$(MAKE) test-interaction
	$(MAKE) test-e2e
	$(MAKE) test-races
	$(MAKE) pilot
	PILOT=on $(MAKE) test-e2e
	PILOT=on $(MAKE) test-races
	PILOT=on $(MAKE) test-evolution
	PILOT=on node tests/workflow.mjs
	PILOT=on $(MAKE) test-access
	PILOT=on $(MAKE) test-inline
	PILOT=on $(MAKE) test-reconnect
	$(MAKE) test-storage
	$(MAKE) test-api
	$(MAKE) baseline
	python3 tests/packet.py finish

.PHONY: impact verify-receipt decisions okf-upstream test-boundaries test-interaction
impact:
	python3 kit/check.py impact "$(ID)"
verify-receipt: okf-check
	python3 kit/check.py verify
decisions:
	python3 kit/check.py decisions
okf-upstream:
	bash kit/official.sh kb
test-boundaries: dependencies
	node tests/boundaries.mjs
test-interaction: dependencies
	node tests/interaction.mjs

.PHONY: test-lifetimes
test-lifetimes: dependencies
	node tests/lifetimes.mjs
	source infra/env.sh test && cargo test --locked -p app --bin app registry_rejects -- --ignored

.PHONY: review-packet
review-packet: verify-receipt
	python3 tests/packet.py

.PHONY: kb-status handoff
kb-status:
	cargo run --quiet --locked -p specctl -- kb status
handoff:
	CARGO_NET_OFFLINE=true $(MAKE) okf-check trace decisions
	cargo test --locked --offline -p shop-kernel -p ports -p messages -p sales-domain -p fulfillment-domain -p sales -p fulfillment -p sales-infra -p fulfillment-infra -p decision-examples
	python3 tests/drift.py
