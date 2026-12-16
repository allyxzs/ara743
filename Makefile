# ARA 743 — Análise de Licenças
.PHONY: build test demo analisar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara743 demo

analisar: build
	./bin/ara743 analisar exemplo/dependencias.json

serve: build
	./bin/ara743 serve

grafico: build
	./bin/ara743 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara743 grafico /tmp/grafico-743.svg
	diff assets/grafico.svg /tmp/grafico-743.svg
	./bin/ara743 demo > /dev/null

clean:
	cargo clean
