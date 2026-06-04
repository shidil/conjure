APP_NAME := Conjure
BUNDLE   := target/release/bundle/macos/$(APP_NAME).app

.DEFAULT_GOAL := help

.PHONY: help
help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

# --- Frontend ----------------------------------------------------------------

.PHONY: ui
ui: ## Build the webview UI (tsc --noEmit && vite build) into ui/dist
	cd ui && npm run build

.PHONY: ui-install
ui-install: ## Install UI npm dependencies
	cd ui && npm install

# --- App bundle --------------------------------------------------------------

.PHONY: bundle
bundle: ## Build the macOS .app bundle (UI build runs via beforeBuildCommand)
	cd app-tauri && cargo tauri build

.PHONY: sign
sign: ## Ad-hoc codesign the .app (mandatory for paste to work)
	codesign --force --deep --sign - $(BUNDLE)

.PHONY: app
app: bundle sign ## Full pipeline: build UI, bundle .app, ad-hoc sign
	@echo "Signed bundle ready: $(BUNDLE)"

.PHONY: run
run: app ## Build, sign, and launch Conjure.app
	open $(BUNDLE)

.PHONY: install
install: app ## Build, sign, and copy Conjure.app to /Applications
	cp -R $(BUNDLE) /Applications/
	open /Applications/$(APP_NAME).app

.PHONY: dev
dev: ## Run the Tauri dev server (UI hot reload; NOT valid for paste smoke)
	cd app-tauri && cargo tauri dev

# --- Quality gates (mirror README "Contributing") ----------------------------

.PHONY: fmt
fmt: ## Check Rust formatting
	cargo fmt --check

.PHONY: clippy
clippy: ## Clippy with warnings denied
	cargo clippy --workspace --all-targets -- -D warnings

.PHONY: test
test: ## Run the workspace test suite
	cargo test --workspace

.PHONY: design-lint
design-lint: ## Lint the design spec (CI gate: zero warnings)
	npx -y @google/design.md lint docs/DESIGN.md

.PHONY: check
check: fmt clippy test ui design-lint ## Run all quality gates

# --- Housekeeping ------------------------------------------------------------

.PHONY: clean
clean: ## Remove Rust target dir and ui/dist
	cargo clean
	rm -rf ui/dist
