.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1563 demo
serve: build
	./bin/ara1563 serve
grafico: build
	./bin/ara1563 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1563 grafico /tmp/ara1563-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1563-grafico-check.svg
	./bin/ara1563 demo > /dev/null
	./bin/ara1563 assess exemplo/marcas.json > /dev/null
clean:
	cargo clean
