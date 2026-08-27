# jxl-rust

This repository is the Pure Rust foundation for a clean-room JPEG XL
implementation. The public crate is intentionally versioned as `0.0.0` and
is not publishable while the ISO/IEC 18181 specifications are being supplied
and reviewed.

The current checkpoint contains checked, typed image storage and resource-limit
APIs. JPEG XL parsing, encoding, decoding, container handling, and metadata
processing are not implemented yet. Codec entry points return an explicit
`UnsupportedFeature::CodecNotImplemented`; they never report an empty or
partial success.

The feature names `decode`, `encode`, `simd`, `multithread`, and `brob` are
reserved for the planned implementation and are default-off. This foundation
has no runtime dependencies and contains no unsafe code.

## License

Licensed under the MIT license.

## Status / milestone checklist

- [x] Independent crate boundary and default-off feature boundary
- [x] Typed U8/U16/F32 per-plane storage
- [x] Native precision metadata without implicit integer-to-float conversion
- [x] Checked dimensions, strides, allocations, and resource limits
- [x] Explicit codec error taxonomy and no false-success stubs
- [x] English and Japanese project documentation
- [ ] ISO/IEC 18181-1:2024 specification supplied through `JXL_SPEC_DIR`
- [ ] ISO/IEC 18181-2:2026 and 18181-3:2025 supplied and reviewed
- [ ] Raw codestream and container parser
- [ ] Level 5/10 decoder
- [ ] Level 5/10 encoder
- [ ] ICC/CICP, extra channels, animation, progressive, and JPEG reconstruction
- [ ] Conformance corpus, fuzzing, Miri/Wasm/MSRV/32-bit validation
- [ ] libjxl black-box performance and compression gates
- [ ] Registry release `jxl-rust 0.1.0`
