# jxl-rust implementation and release checklist

This is a reusable gate document. A checked item means that the corresponding
evidence exists; the foundation crate does not claim that any unchecked codec
work is implemented.

## Current foundation checkpoint

- [x] Independent nested repository and `codex/jpeg-xl` development branch
- [x] `jxl-rust` package scaffold at `0.0.0`, `publish = false`, MSRV 1.91,
      edition 2024, MIT license
- [x] Runtime dependency set is empty
- [x] Default-off `decode`, `encode`, `simd`, `multithread`, and `brob`
      feature boundaries
- [x] `U8`, `U16`, and `F32` typed per-plane owned and borrowed storage
- [x] Native precision metadata with no implicit integer-to-F32 conversion
- [x] Checked dimensions, sample-unit stride, slice coverage, allocation size,
      and resource budgets
- [x] Explicit error taxonomy and regression tests for invalid layouts,
      precision mismatch, limits, option conflicts, and overflow paths
- [x] Codec entry points explicitly return `CodecNotImplemented`; no empty or
      partial success is reported
- [x] Safe scalar-only implementation with `#![deny(unsafe_code)]`
- [x] English/Japanese README and this checklist
- [ ] ISO/IEC 18181-1:2024, -2:2026, and -3:2025 supplied via `JXL_SPEC_DIR`

## Fixed release order

- [ ] Publish and consumer-verify `icc-profile 0.1.0`
- [ ] Implement, verify, tag, publish, and consumer-verify `jxl-rust 0.1.0`
- [ ] Integrate and publish `wml2 0.0.29`
- [ ] Never publish a downstream crate before its upstream registry consumer
      verification is complete

## ICC prerequisite

- [ ] CMS transform API, D50 PCS, curves, matrix/TRC, CLUT, mAB/mBA, intents,
      MPE/float paths, and explicit CMYK adapter
- [ ] ICC malformed/overflow, LittleCMS oracle, threading, Wasm, Miri, and
      fuzz gates
- [ ] ICC release PR, clean checkout, package list, locked dry-run, tag,
      registry publish, empty consumer, docs.rs, and GitHub Release checks

## JPEG XL codec milestones

- [ ] Clean-room design review against the supplied ISO texts; no existing
      JXL source is copied or consulted
- [ ] Raw codestream/container (`jxlc`, `jxlp`, metadata, Brotli boxes)
- [ ] Modular and VarDCT Level 5/10 decoder
- [ ] Lossless and lossy encoder with the agreed libjxl-compatible options
- [ ] 8/16/32-bit and float/HDR, Gray/RGB/CMYK, alpha/extra channels
- [ ] Animation, progressive output, ICC/CICP, and JPEG reconstruction
- [ ] Stateful sequence decoder, limits, malformed/truncated/oversized input
      behavior, and no panic/OOM/partial success

## Corpus, oracle, and performance gates

- [ ] At least 20 permanent CC0 official-conformance-derived samples in the
      configured permanent corpus directory under `test_data`
- [ ] At least 10 categories, with source URL, license, commit, SHA-256,
      dimensions, bit depth, profile, and frame manifest
- [ ] Native lossless exact match including alpha and invisible pixels
- [ ] Lossy Butteraugli and SSIMULACRA2 thresholds against libjxl
- [ ] Rust/libjxl mutual decode and JPEG byte-identical reconstruction
- [ ] Scalar/SIMD identical output, fuzz, Miri, Wasm, 32-bit, MSRV, Clippy,
      rustdoc, package, and feature-matrix gates
- [ ] Same-host throughput at least 80% of libjxl and geometric-mean size no
      more than 10% larger

## WML2 integration and publication gates

- [ ] Exclude nested `jxl` from the parent workspace; preserve independent
      nested commits and never stage unrelated WebP or sample changes
- [ ] Add default-off `jxl`, `jxlenc`, `jxl-simd`, and `multithread` forwarding
- [ ] Add raw/container dispatch, extension/error/metadata mapping, and retain
      `init -> next -> draw -> terminate` plus Abort callback contracts
- [x] Add `docs/wml2-color-pipeline-v2.md` specification for U8/U16/F32,
      Gray/RGB/CMYK, ICC/CICP, alpha, planar/interleaved, stride, extras, and
      animation without silently truncating legacy RGBA8 (parent reference:
      `../docs/wml2-color-pipeline-v2.md`)
- [ ] Registry-only `jxl-rust = 0.1.0` and `icc-profile = 0.1.0` in package
      archives; no path or git dependency in metadata, lock, or consumer
- [ ] Clean-main package, locked dry-run, annotated tag, registry publish,
      empty consumer, docs.rs, GitHub Release, CI, and commit/tag consistency
