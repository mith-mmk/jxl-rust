# jxl-rust

Pure Rust・clean-room JPEG XL 実装の基盤crateです。ISO/IEC 18181 の本文が
提供され、レビューが完了するまで公開しないため、現在のcrateバージョンは
`0.0.0`、`publish = false`です。

現段階では、checkedな型付き画像ストレージとresource limit APIだけを提供します。
JPEG XLの解析・encode・decode・container・metadata処理は未実装です。codecの入口は
空の成功や部分成功を返さず、常に明示的な
`UnsupportedFeature::CodecNotImplemented`を返します。

`decode`、`encode`、`simd`、`multithread`、`brob` featureは実装予定の境界として
default-offで予約しています。この基盤crateのruntime依存はなく、unsafeも使用しません。

ライセンスはMITです。

## 実装チェックリスト

- [x] 独立crate境界とdefault-off feature境界
- [x] U8/U16/F32の型付きper-plane storage
- [x] 整数からfloatへの暗黙変換をしないnative precision metadata
- [x] dimensions・stride・allocation・resource limitのchecked化
- [x] 明示的なcodec error taxonomyと偽成功防止
- [x] 英日ドキュメント
- [ ] `JXL_SPEC_DIR`経由のISO/IEC 18181-1:2024提供
- [ ] ISO/IEC 18181-2:2026、18181-3:2025の提供とレビュー
- [ ] raw codestream / container parser
- [ ] Level 5/10 decoder
- [ ] Level 5/10 encoder
- [ ] ICC/CICP、extra channels、animation、progressive、JPEG reconstruction
- [ ] conformance corpus、fuzz、Miri/Wasm/MSRV/32-bit検証
- [ ] libjxl black-box性能・圧縮率gate
- [ ] registry公開 `jxl-rust 0.1.0`
