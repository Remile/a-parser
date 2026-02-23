.PHONY: help build release test clean install run help

BINARY_NAME=log-parser
INSTALL_PATH=/usr/local/bin
CARGO=cargo

help:
	@echo "Log Parser - Makefile"
	@echo ""
	@echo "Available targets:"
	@echo "  build    - Build debug version"
	@echo "  release  - Build release version (optimized)"
	@echo "  test     - Run tests"
	@echo "  clean    - Clean build artifacts"
	@echo "  install  - Install binary to $(INSTALL_PATH)"
	@echo "  run      - Run with sample log file"

build:
	$(CARGO) build

release:
	$(CARGO) build --release

test:
	$(CARGO) test --lib

test-all:
	$(CARGO) test

clean:
	$(CARGO) clean
	rm -f $(BINARY_NAME)

install: release
	cp target/release/$(BINARY_NAME) $(INSTALL_PATH)/$(BINARY_NAME)
	chmod +x $(INSTALL_PATH)/$(BINARY_NAME)

run:
	@echo "Running with test log..."
	@./target/release/$(BINARY_NAME) -f /tmp/test.log -r '(\d{3})' -g 1
