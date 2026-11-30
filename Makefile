.PHONY: dev import sync validate test build check fmt container release

dev: import
	cargo run --locked -- serve
import:
	cargo run --locked -- import
sync:
	cargo run --locked -- sync
validate:
	cargo run --locked -- validate
build:
	cargo build --locked --release
fmt:
	cargo fmt
check:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked

test:
	cargo test --locked
container:
	docker build -t highinference:local .
release:
	python3 scripts/release.py
