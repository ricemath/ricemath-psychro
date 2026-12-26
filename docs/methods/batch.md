# Methods of the batch functions (src/batch.rs)

## batch_kernel

**Calculates:** the name of the kernel that the batch functions use. It calculates no physical
quantity and has no input.

**Steps in the code:** with the feature `simd` it returns `crate::simd::kernel_name()`, which
is `"x86-64-v3 avx2"` or `"aarch64 neon"` when the processor allows it and `"scalar"` otherwise.
Without the feature it returns `"scalar"`.

**Range and errors:** none; it cannot fail.

**Source:** a definition (a simple helper). No formula and no outside source.
