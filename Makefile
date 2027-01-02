# Les ordres de cada dia. Qui les fa de veres és cargo.
VERSIO := $(shell git describe --always --dirty=-amb-canvis)

.PHONY: prova instala xat

# Compila i comprova-ho tot: la forma del codi, els avisos i les proves.
prova:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo test --workspace --locked --quiet
	bash eines/publica/prova.sh

# Un WhatsApp de mentida, amb socis inventats, per provar com s'entra.
xat:
	cargo run --quiet --locked --package espigol --example xat

# Instal·la el programa a ~/.cargo/bin/espigol. Si ja n'hi ha un que no ha
# posat cargo, com podria ser la versió 1, s'atura i no el toca.
instala:
	ESPIGOL_VERSIO=$(VERSIO) cargo install --path crates/espigol --locked --quiet
	~/.cargo/bin/espigol --version
