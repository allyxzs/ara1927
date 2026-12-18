.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1927 demo
serve: build
	./bin/ara1927 serve
grafico: build
	./bin/ara1927 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1927 grafico /tmp/ara1927-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1927-grafico-check.svg
	./bin/ara1927 demo > /dev/null
	./bin/ara1927 build exemplo/blend.json > /dev/null
clean:
	cargo clean
