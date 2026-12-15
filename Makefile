# ARA 679 — Auditor de Automações
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara679 demo

serve: build
	./bin/ara679 serve

grafico: build
	./bin/ara679 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara679 grafico /tmp/grafico-679.svg
	diff assets/grafico.svg /tmp/grafico-679.svg
	./bin/ara679 verificar exemplo/trilha.jsonl
	./bin/ara679 consultar --quem robo-backup exemplo/trilha.jsonl

clean:
	cargo clean
