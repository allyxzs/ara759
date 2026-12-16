# ARA 759 — Gateway de APIs
.PHONY: build test demo simular serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara759 demo

simular: build
	./bin/ara759 simular exemplo/trafego.json

serve: build
	./bin/ara759 serve

grafico: build
	./bin/ara759 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara759 grafico /tmp/grafico-759.svg
	diff assets/grafico.svg /tmp/grafico-759.svg

clean:
	cargo clean
