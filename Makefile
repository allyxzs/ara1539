.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1539 demo
serve: build
	./bin/ara1539 serve
grafico: build
	./bin/ara1539 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1539 grafico /tmp/ara1539-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1539-grafico-check.svg
	./bin/ara1539 demo > /dev/null
	./bin/ara1539 analyze exemplo/input.json > /dev/null
clean:
	cargo clean
