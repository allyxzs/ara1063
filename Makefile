.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1063 demo
serve: build
	./bin/ara1063 serve
grafico: build
	./bin/ara1063 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1063 grafico /tmp/ara1063-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1063-grafico-check.svg
	./bin/ara1063 demo > /dev/null
	./bin/ara1063 assess exemplo/corredores.json > /dev/null
clean:
	cargo clean
