Document the public batch function with Usage, Errors, Examples, and See also sections.
Use the implementation and repository specifications to verify units, ranges, and errors.
Keep signatures, behavior, tests, and fixtures unchanged.
Validate doctests, rustdoc links, and the required project gate.
Verified batch_kernel is the single explicit public function; CodeGraph has no indexed Rust source, so inspected the local implementation.
Added concise rustdoc for batch_kernel with a portable assertion and two related function links; focused doctest is compiling.
Focused doctest passed. Gate passed formatting and Rust clippy, then failed on existing C clang-tidy errors; validating Rust tests and rustdoc directly without changing unrelated files.
Finished: workspace cargo test passed, including all 96 doctests; cargo doc --workspace --no-deps passed with warnings denied. Full gate remains blocked by pre-existing C clang-tidy errors (also reported Go lint baseline exceptions); no unrelated files changed.
