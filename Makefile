.PHONY: all build run clean install test

all: build

build:
	cargo build --release

run: build
	./target/release/rust-gchat "你好"

install: build
	cp target/release/rust-gchat ~/bin/gchat
	cp target/release/rust-gchat ~/bin/turing
	@echo "✅ Installed to ~/bin/gchat and ~/bin/turing"

clean:
	cargo clean

test: build
	@echo "=== Testing GChat ==="
	export GCHAT_BASE_URL="https://google-api.aihang365.com/v1/chat/completions" && \
	./target/release/rust-gchat "1+1=?" | head -5
	@echo "\n=== Testing Turing ==="
	export TURING_BASE_URL="https://api.zyai.online/v1/chat/completions" && \
	export TURING_KEY="sk-GjEb3cQTgARu7iXJA7F550E0C06f40599333B2E525FaFcAf" && \
	./target/release/rust-gchat "1+1=?" | head -5

check-size:
	@echo "=== Binary Size ==="
	@ls -lh target/release/rust-gchat | awk '{print "Size:", $$5}'

check-memory:
	@echo "=== Memory Usage ==="
	@echo "Run manually: /usr/bin/time -v ./target/release/rust-gchat 'test'"
