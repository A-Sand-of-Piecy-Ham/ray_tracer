.PHONY: build run

build:
	cargo build --release

# Call the binary directly: the grader's run step cannot resolve crates through cargo.
run:
	./target/release/ray_tracer $(file)
