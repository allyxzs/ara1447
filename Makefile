.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1447 demo
grafico:
	./bin/ara1447 grafico assets/grafico.svg
serve:
	./bin/ara1447 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1447 grafico /tmp/ara1447-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1447-grafico-check.svg
	./bin/ara1447 demo > /dev/null
	./bin/ara1447 model exemplo/classroom.json > /dev/null
clean:
	cargo clean
