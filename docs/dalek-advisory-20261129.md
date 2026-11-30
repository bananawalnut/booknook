# Curve25519 dependency qualification — November 29, 2026

The automatic [Contracts run for main 8ae0935](https://github.com/bananawalnut/booknook/actions/runs/46333992418) failed the fresh RustSec audit in both lockfiles. It found [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html), published November 29, in curve25519-dalek 4.1.3 through ed25519-dalek 2.2.0. The SDK 0.4.2 and native 2803 publication receipts retain their original dates and findings; they do not establish a current advisory pass.

The upstream issue affects scalar multiplication using the AVX-512 backend. For the locked 4.1.3 version, that backend requires nightly Rust and a CPU with the relevant AVX-512 features. The advisory lists stable Rust or a serial backend as workarounds for that version. The shipped arm64 Apple binaries and WASM target do not execute this x86_64 backend. The portable Rust source SDK can be built by other consumers, so the complete dependency gate remains required. [Official advisory text](https://raw.githubusercontent.com/RustSec/advisory-db/main/crates/curve25519-dalek/RUSTSEC-2026-0620.md)

The repair candidate uses stable ed25519-dalek 3.0.0 and locks curve25519-dalek 5.1.0 in both dependency graphs. The advisory lists 5.1.0 as patched; it lists no patched 4.x release. Native PKCS#8 and zeroization features remain enabled. The new dependency minimum is Rust 1.85, already required by the workspace’s Rust 2024 edition. Other direct dependency families retain their existing versions.

This source increment is versioned as **SDK 0.4.3 / native build 2026112901**. Neither candidate is published or installed. The normal Mac remains the verified build 2803; the last verified physical iPad remains build 1802. No earlier release assets are replaced.

An independently signed Node.js/OpenSSL fixture checks the existing Castalia v2 issuer/holder signatures and canonical JSON byte for byte against the Rust producer and verifier. The fixture uses only the existing public synthetic seed values. The upstream encrypted recovery vector continues to exercise PKCS#8 decoding and fresh explicit approval. These are compatibility tests, not real issuer/holder consent.

Fresh cargo-audit 0.22.1 checks pass both locks against official RustSec snapshot `05e4504`, with 1,590 advisories and no vulnerability, unsound or yanked findings. The existing unmaintained notices remain three and two. No architecture, OS, severity or advisory-ignore filters were applied. [Source qualification evidence](dalek-dependency-qualification-evidence.json)

Metadata checks pass: both locks select the patched curve version, the license inventory contains 380 packages with no missing declarations, and package resources match. Rust execution, Apple/WASM consumers, fresh replacement archives and public downloads remain pending. Current source qualification and package receipts will be recorded separately; the audit policy has no new ignores or target filters.
