# Variables
RUSTFLAGS := RUSTFLAGS="-D warnings"

.PHONY: all
all: check

.PHONY: build
build:
	$(RUSTFLAGS) cargo build

.PHONY: test
test: build
	$(RUSTFLAGS) cargo test

.PHONY: doc
doc: test
	$(RUSTFLAGS) cargo doc --no-deps

# Verifica que las dependencias cumplan con las licencias permitidas
# Requiere: cargo install cargo-deny
.PHONY: license-check
license-check:
	cargo deny check licenses

# Busca vulnerabilidades conocidas en tus dependencias de Cargo.lock
# Requiere: cargo install cargo-audit
.PHONY: security-check
security-check:
	cargo audit --ignore RUSTSEC-2020-0036 --ignore RUSTSEC-2019-0036

# Tarea unificada para correr todo el flujo de calidad de código
.PHONY: check
check: build test doc license-check security-check