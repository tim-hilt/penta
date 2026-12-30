# Terminal-only build entry points; no Xcode GUI needed.
SWIFT_SRC := apple/penta apple/pentaShare apple/pentaTests apple/pentaUITests
XCODEBUILD := cd apple && xcodebuild -quiet -allowProvisioningUpdates -scheme penta
# ONLY="pentaUITests/TasksUITests pentaTests/FooTests/testBar" runs just those tests.
XCTEST := scripts/apple-test.sh $(foreach t,$(ONLY),-only-testing:$(t))

# Simulators matching the project's target devices.
SIM_IPHONE := iPhone 15 Pro
SIM_IPAD := iPad Pro (12.9-inch) (4th generation)
# The same iPad also exists with iOS 27, so the iPadOS 26 one has its own name.
SIM_IPAD26 := $(SIM_IPAD) iPadOS 26
SIM ?= $(SIM_IPHONE)

CORE_XCFRAMEWORK := apple/Generated/pentaCoreFFI.xcframework
CORE_SOURCES := Cargo.toml Cargo.lock scripts/build-core-apple.sh $(shell find crates -type f)

.PHONY: web-wasm web-install web-lint web-test web-cgi-test web-test-browser web-record-references web-fmt web-dev core-apple apple-project build ipa test test-ios test-ui test-ipad record-references lint fmt check release-notes sim run clean golden-fixtures bench visual-parity visual-parity-app screenshot sizes unicode-tables bindings-test web-bindings-bench

# The web app (web/): the core as wasm in web/generated (rebuilt only when the
# Rust sources change), Bun for packages and the dev server.
WEB_WASM := web/generated/penta_web.js

web-wasm: $(WEB_WASM)

$(WEB_WASM): $(CORE_SOURCES) scripts/build-web-wasm.sh
	scripts/build-web-wasm.sh

# The web backend of the bindings generator on its test interface, as wasm, for Vitest; never ships.
WEB_BINDINGS_TEST := target/web-bindings-test/penta.js

$(WEB_BINDINGS_TEST): $(CORE_SOURCES) scripts/build-web-bindings-test.sh
	scripts/build-web-bindings-test.sh

web-install: web/node_modules

web/node_modules: web/package.json web/bun.lock
	cd web && bun install --frozen-lockfile
	@touch web/node_modules

web-fmt: web-install
	cd web && bun run format

# Cheapest first; types need the generated wasm bindings.
web-lint: web-install
	cd web && bun run format:check && bun run lint
	$(MAKE) web-wasm $(WEB_BINDINGS_TEST)
	cd web && bun run typecheck

# Vitest on Node, against the real wasm and the bindings generator's test wasm.
web-test: web-install web-wasm $(WEB_BINDINGS_TEST)
	cd web && bun run test

# The fetch script against a local site, in the BusyBox image it runs in
# (needs Docker; skipped with a warning when it isn't running).
web-cgi-test:
	@docker info >/dev/null 2>&1 || { echo 'warning: web-cgi-test skipped: Docker is not running' >&2; exit 0; }; \
	docker run --rm -v '$(CURDIR)/web/cgi-bin:/cgi:ro' busybox:musl sh /cgi/fetch.test.sh

# Renderer tests in Chromium with WebGPU (reference images, pixel probes); kept
# out of `make check` as they need a GPU. Run `cd web && bunx playwright-core
# install chromium` once. See docs/web-renderer-reference-images.md.
web-test-browser: web-install web-wasm
	cd web && bun run test:browser

# Re-records the web renderer reference images that no longer match (and
# creates missing ones); review the diff of web/references before committing.
web-record-references: web-install web-wasm
	cd web && RECORD_REFERENCES=1 bun run test:browser

# Dev server: http://localhost:3000
web-dev: web-install web-wasm
	cd web && bun run dev

# Rust core -> XCFramework + Swift bindings in apple/Generated (rebuilt only
# when the Rust sources change).
core-apple: $(CORE_XCFRAMEWORK)

$(CORE_XCFRAMEWORK): $(CORE_SOURCES)
	scripts/build-core-apple.sh

# The project references the generated files, so they must exist first.
apple-project: core-apple
	scripts/make-test-certs.sh >/dev/null 2>&1
	cd apple && MARKETING_VERSION=$$(../scripts/version.sh) xcodegen generate --quiet

# Regenerates the project first, so new Swift files are picked up.
build: apple-project
	$(XCODEBUILD) build -destination 'platform=macOS'
	$(XCODEBUILD) build -destination 'generic/platform=iOS Simulator'

# Builds an unsigned penta.ipa for sideloading on an iPhone or iPad
# (TARGETED_DEVICE_FAMILY is 1,2). SideStore, AltStore and similar tools
# re-sign it on the device, so no provisioning profile is embedded. They grant
# what the binaries' entitlements ask for, so app and Share extension are signed
# ad hoc with theirs (the App Group), inside out.
IPA_PRODUCT := 'apple/build/Build/Products/Release-iphoneos/Penta.app'
ipa: apple-project
	@# Xcode's note on the generic destination is noise; drop it, keep the exit code.
	@mkdir -p apple/build
	$(XCODEBUILD) build -configuration Release -destination 'generic/platform=iOS' \
		-derivedDataPath build CODE_SIGNING_ALLOWED=NO 2>build/xcodebuild.err || { cat build/xcodebuild.err >&2; exit 1; }
	@grep -v 'is missing operatingSystemVersion' apple/build/xcodebuild.err >&2 || true
	rm -rf apple/build/Payload apple/build/penta.ipa
	mkdir -p apple/build/Payload
	cp -R $(IPA_PRODUCT) apple/build/Payload/
	for bundle in apple/build/Payload/Penta.app/PlugIns/pentaShare.appex apple/build/Payload/Penta.app; do \
		codesign -f -s - --entitlements apple/Config/App.entitlements $$bundle || exit 1; done
	cd apple/build && zip -qry penta.ipa Payload
	@echo "apple/build/penta.ipa"

test: apple-project
	cargo test --workspace --locked
	@# The App Group entitlement needs a provisioning profile, i.e. a developer account; tests run without it.
	$(XCTEST) -destination 'platform=macOS' CODE_SIGN_IDENTITY=- CODE_SIGN_ENTITLEMENTS=

test-ios: apple-project sim
	scripts/boot-sim.sh '$(SIM)'
	$(XCTEST) -destination 'platform=iOS Simulator,name=$(SIM)'

# XCUITests (Gallery → Canvas → back); kept out of `make test`, as UI tests on
# macOS need the Accessibility permission. The slow drag tests run only with SLOW=1.
test-ui: apple-project sim
	scripts/boot-sim.sh '$(SIM)'
	$(if $(SLOW),TEST_RUNNER_PENTA_SLOW_UI=1) SCHEME=pentaUITests LOG=/tmp/penta-ui-test.log $(XCTEST) -destination 'platform=iOS Simulator,name=$(SIM)'

# Unit and UI tests on the iPad with iPadOS 26 (the user's iPad); not part of
# `make check`. ONLY picks tests of either suite; a suite without any is skipped.
# Booting first absorbs a new simulator's slow first launch.
test-ipad: apple-project
	@runtime=$$(xcrun simctl list runtimes available | grep -o 'com.apple.CoreSimulator.SimRuntime.iOS-26-[0-9]*' | tail -1); \
	test -n "$$runtime" || { echo 'error: no iOS 26 simulator runtime installed' >&2; exit 1; }; \
	id=$$(xcrun simctl list devices available | grep -F '    $(SIM_IPAD26) (' | grep -oE '[0-9A-F]{8}(-[0-9A-F]{4}){3}-[0-9A-F]{12}'); \
	test -n "$$id" || id=$$(xcrun simctl create '$(SIM_IPAD26)' '$(SIM_IPAD)' "$$runtime") || exit 1; \
	scripts/boot-sim.sh "$$id" || exit 1; \
	dest="platform=iOS Simulator,id=$$id"; \
	status=0; \
	if test -z '$(ONLY)' -o -n '$(filter pentaTests%,$(ONLY))'; then \
		scripts/apple-test.sh -destination "$$dest" $(foreach t,$(filter pentaTests%,$(ONLY)),-only-testing:$(t)) || status=1; fi; \
	if test -z '$(ONLY)' -o -n '$(filter pentaUITests%,$(ONLY))'; then \
		SCHEME=pentaUITests LOG=/tmp/penta-ui-test.log scripts/apple-test.sh -destination "$$dest" $(foreach t,$(filter pentaUITests%,$(ONLY)),-only-testing:$(t)) || status=1; fi; \
	exit $$status

# Re-records the renderer reference images that no longer match (and creates
# missing ones) on macOS; review the diff of apple/pentaTests/References
# before committing. See docs/renderer-reference-images.md.
record-references: apple-project
	TEST_RUNNER_RECORD_REFERENCES=1 $(XCTEST) -destination 'platform=macOS' ENABLE_APP_SANDBOX=NO

# The pre-commit hook runs this (enable: git config core.hooksPath .githooks).
lint:
	swift format lint --strict -r $(SWIFT_SRC)
	scripts/check-dependencies.sh
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -q -- -D warnings
	@# ADR-0009, ADR-0017: penta-base has no dependencies, penta-drawing only penta-base, penta-tasks only penta-base and penta-search, penta-command-menu only the Contexts' crates and penta-search, penta-cli only penta-base, penta-cloud and penta-tasks (ADR-0043), penta-search only penta-base, penta-notes and penta-bookmarks only penta-base and penta-search.
	@test "$$(cargo tree -p penta-base -e normal --depth 1 --prefix none --locked | wc -l)" -eq 1 \
		|| { echo 'error: crates/base must not have dependencies (ADR-0009)'; exit 1; }
	@test "$$(cargo tree -p penta-drawing -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-drawing " \
		|| { echo 'error: crates/drawing may only depend on penta-base (ADR-0009)'; exit 1; }
	@test "$$(cargo tree -p penta-tasks -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-search penta-tasks " \
		|| { echo 'error: crates/tasks may only depend on penta-base and penta-search (ADR-0017)'; exit 1; }
	@test "$$(cargo tree -p penta-search -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-search " \
		|| { echo 'error: crates/search may only depend on penta-base (ADR-0017)'; exit 1; }
	@test "$$(cargo tree -p penta-notes -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-notes penta-search " \
		|| { echo 'error: crates/notes may only depend on penta-base and penta-search (ADR-0017)'; exit 1; }
	@test "$$(cargo tree -p penta-bookmarks -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-bookmarks penta-search " \
		|| { echo 'error: crates/bookmarks may only depend on penta-base and penta-search (ADR-0017)'; exit 1; }
	@test "$$(cargo tree -p penta-command-menu -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-bookmarks penta-command-menu penta-notes penta-search penta-tasks " \
		|| { echo 'error: crates/command-menu may only depend on the Contexts and penta-search (ADR-0017)'; exit 1; }
	@test "$$(cargo tree -p penta-cli -e normal --depth 1 --prefix none --locked | cut -d' ' -f1 | sort | tr '\n' ' ')" = "penta-base penta-cli penta-cloud penta-tasks " \
		|| { echo 'error: crates/cli may only depend on penta-base, penta-cloud and penta-tasks (ADR-0043)'; exit 1; }

fmt: web-fmt
	swift format -i -r $(SWIFT_SRC)
	cargo fmt --all

# The web app's formatting, lint, wasm build and Node tests, then fixes the
# native formatting, lints and runs the Rust tests and the CGI test: cheapest
# failure first. Run this before committing.
check: web-lint web-test fmt lint
	cargo test --workspace --locked -q
	@$(MAKE) --no-print-directory bindings-test
	@$(MAKE) --no-print-directory web-cgi-test

# Prints the next version and the changelog since the last tag (cliff.toml);
# changes nothing. Tag a release with that version to ship it.
release-notes:
	@git cliff --bump --unreleased --strip header 2>/dev/null | sed '/^$$/N;/^\n$$/D'
	@echo "next version: $$(git cliff --bumped-version 2>/dev/null)"

# Creates the SIM device unless it exists.
sim:
	xcrun simctl list devices available | grep -qF '    $(SIM) (' || xcrun simctl create '$(SIM)' '$(SIM)'

# Builds and launches on SIM; screenshot: xcrun simctl io booted screenshot /tmp/wt.png
run: apple-project sim
	$(XCODEBUILD) build -destination 'platform=iOS Simulator,name=$(SIM)' -derivedDataPath build
	scripts/boot-sim.sh '$(SIM)'
	xcrun simctl install '$(SIM)' 'apple/build/Build/Products/Debug-iphonesimulator/Penta.app'
	xcrun simctl launch --terminate-running-process '$(SIM)' com.timhilt.penta

# Regenerates the committed golden fixtures from the pinned Excalidraw checkout
# (see scripts/golden/README.md). Needs Node; `make test` does not.
golden-fixtures:
	cd scripts/golden && npm ci --no-audit --no-fund && node generate.mjs

# Visual parity review (docs/visual-parity.md): regenerates the fixtures and
# exports them from excalidraw.com (needs network and Google Chrome) and from
# the app, into docs/visual-parity.
visual-parity: visual-parity-app
	cd scripts/visual-parity && npm ci --no-audit --no-fund && node fixtures.mjs && node excalidraw.mjs

visual-parity-app: apple-project
	TEST_RUNNER_RECORD_VISUAL_PARITY=1 $(XCTEST) -destination 'platform=macOS' ENABLE_APP_SANDBOX=NO \
		-only-testing:pentaTests/VisualParityTests

# Measures the core's open time for the 1,000-Element Benchmark Scene and its
# share of one input event in the 5,000-Element one, and the core's time for
# a Tasks screen over 1,000 Tasks, a Command Menu query over 4,500 Items, and
# what reads Books: a large EPUB, a Library and a WebDAV listing.
# See docs/performance-benchmarks.md for the full procedure.
# Every Context's benchmarks run; the target fails at the end if any missed.
bench:
	@failed=0; \
	for crate in penta-drawing penta-tasks penta-command-menu penta-books penta-cloud; do \
		cargo test --release --locked -q -p $$crate --lib -- --ignored --nocapture --test-threads=1 benchmarks:: || failed=1; \
	done; \
	$(MAKE) --no-print-directory web-bindings-bench || failed=1; \
	exit $$failed

# The web backend of the bindings generator against `wasm-bindgen` (ADR-0049) for small
# values, long strings and large lists of records, in Node; fails if ours is more than 10 % slower.
web-bindings-bench:
	scripts/web-bindings-bench.sh

# The Swift backend of the bindings generator outside the app (ADR-0049):
# round-trips every kind of value between Rust and Swift under Address
# Sanitizer and counts allocations to find leaks.
bindings-test:
	scripts/bindings-test.sh test

# Release sizes in bytes of what ships (Mac, Share extension, iOS, .ipa, web),
# built as the releases are; the baseline is in docs/performance-benchmarks.md.
sizes:
	scripts/sizes.sh

# Regenerates the Unicode tables of penta-base from the Unicode Character Database (needs network).
unicode-tables:
	scripts/unicode-tables.py

clean:
	rm -rf apple/penta.xcodeproj apple/build apple/Generated target web/generated web/dist

# Screenshot of the Canvas with the sample Drawing open, for looking at layout:
# make screenshot DEVICE=mac|ipad|iphone|web [SCREEN=canvas|dimensions|fonts|settings|books|reader|tasks|task|filters|filter|grouped|notes|note|bookmarks|article|bookmark|article-find|menu] [ACCENT=<#rrggbb>] [APPEARANCE=light|dark] [OUT=/tmp/wt-<device>.png]
DEVICE ?= iphone
screenshot: $(if $(filter web,$(DEVICE)),web-install web-wasm,apple-project)
	DEVICE=$(DEVICE) SCREEN='$(SCREEN)' ACCENT='$(ACCENT)' APPEARANCE='$(APPEARANCE)' OUT='$(OUT)' NOBUILD='$(NOBUILD)' scripts/screenshot.sh
