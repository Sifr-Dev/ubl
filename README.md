# UBL — Universal Build Language

**UBL is a content-addressed, polyglot build system with a formal driver protocol.** Every language gets its own driver executable that speaks Protocol Buffers over stdin/stdout. UBL core knows nothing about any language — it only manages targets, actions, artifacts, and hashes.

## Why UBL?

- **No WASM.** Unlike the previous architecture, drivers are native executables speaking protobuf over pipes. No nightly Rust, no wasmtime, no WIT, no component model.
- **Protocol Buffers as the universal contract.** One `.proto` file, code-generated stubs for every driver language. The same pattern that made LSP successful, applied to build systems.
- **Content-addressed everything.** Every file, directory, and action output is identified by SHA-256. Cache is self-verifying. No timestamps, no stale cache.
- **Filesystem monitoring.** The watcher (notify crate) eliminates filesystem scans. Sub-second "nothing to do" checks even in million-file repos.
- **Language-agnostic core.** UBL knows nothing about Rust, Python, Go, or any other language. All language logic lives in driver executables.
- **Cross-language FFI tracking.** Automatic detection of FFI boundaries between languages enables proper build ordering and IDE integration.

## Quick Start

```bash
# Build everything
ubl build :all

# Watch mode (continuos build on file changes)
ubl watch

# Check what would rebuild if you change a file
ubl query deps src/main.rs

# Run garbage collection
ubl gc
```

## Architecture

```
UBL Core (Rust)                    Driver (any language)
    │                                      │
    │──── HandshakeRequest ───────────────→│
    │←─── HandshakeResponse ←─────────────│
    │──── Action ─────────────────────────→│
    │←─── ActionResult ←──────────────────│
    │──── Empty (shutdown) ───────────────→│
    │                                      │
```

See `ARCHITECTURE.md` for the full technical specification.

## License

MIT — see `LICENSE`.

## Project Status

**Phase 0 (Scaffolding):** Complete. Ready for implementation.
**Phase 1-9:** See `ROADMAP.md`.
