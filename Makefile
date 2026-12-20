export CARGO_TARGET_DIR := $(CURDIR)/target
.PHONY: all portable native host test test-native demo clean
all: portable
host:
	cargo build --locked
portable: host
	mkdir -p build/portable
	for file in src/*.rt; do sed '/^#!\[dialect(Rust)\]/d' "$$file" > "build/portable/$$(basename "$$file" .rt).rs"; done
	rustc --edition=2024 build/portable/main.rs -o build/research
native: host
	./scripts/rattle.sh
test-native: native
	cargo test --locked
	sh tests/smoke.sh
test: portable
	rustc --edition=2024 --test build/portable/main.rs -o build/tests
	build/tests
	cargo test --locked
	sh tests/smoke.sh
demo: portable
	./tradingagents --demo
clean:
	cargo clean
	rm -rf build/portable build/research build/tests
