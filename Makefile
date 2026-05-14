.PHONY: all build check test run dev docker-up docker-down docker-up-prod docs-clean graphify graphify-update

# ── Rust Backend ──────────────────────────────────────────────

all: check

build:
	cargo build --release

check:
	cargo check

test:
	cargo test

run:
	cargo run -p optimus-server

# ── Frontend (Bun) ────────────────────────────────────────────

install-fe:
	cd frontend && bun install

dev-fe:
	cd frontend && bun run dev

build-fe:
	cd frontend && bun run build

# ── Docker ────────────────────────────────────────────────────

docker-up:
	docker compose --profile dev up --build

docker-up-prod:
	docker compose --profile prod up --build -d

docker-down:
	docker compose --profile '*' down

docker-clean:
	docker compose --profile '*' down -v --rmi local

# ── Docs cleanup ──────────────────────────────────────────────

docs-clean:
	rm -rf target/
	rm -rf frontend/dist/
	rm -rf frontend/node_modules/

# ── Graphify ──────────────────────────────────────────────────

graphify:
	@echo "Run: @graphify ."
	@echo "Full pipeline on current directory"

graphify-update:
	@echo "Run: @graphify . --update"
	@echo "Incremental re-extraction"
