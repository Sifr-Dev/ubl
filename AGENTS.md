# UBL — AI Coordination Context

> **Absolute Mandate:** All code is production-grade, flawless, zero-compromise. Every design decision must outperform every equivalent system in the world. No hacks, no `#[allow(dead_code)]`, no unwrap in library code, no dropped fields, no shortcuts. If the architecture requires a change, change the architecture — do not paper over it.
>
> **License:** MIT open-source. All of UBL is MIT. The proprietary counterpart is Prism (separate repo).

## The North Star

A single `ubl build` in a Rust+Python+Go+TypeScript monorepo produces **one unified output package**. UBL knows nothing about any language — it only manages targets, actions, artifacts, and hashes. All language-specific logic lives in driver executables that speak the UDP (UBL Driver Protocol) — Protocol Buffers over stdin/stdout.

Every standalone compiler on earth is slower because it is single-language island logic. UBL's cache is global (content-addressed). UBL's executor is cross-language critical-path. UBL's file watcher eliminates filesystem scans entirely.

This is not incremental — it is a category change.

## Architecture

```
ubl-core/                  # Core build engine (Rust)
  src/
    cas/                   # Content-addressed store
    graph/                 # Action graph
    scheduler/             # Build scheduler / executor
    watcher/               # Filesystem watcher (notify crate)
    driver/                # Driver manager (subprocess lifecycle)
    cli/                   # CLI commands (build, watch, query, gc)
ubl-driver-rust/           # Reference driver: Rust compilation
ubl-driver-c/              # C driver
ubl-driver-cxx/            # C++ driver
ubl-driver-zig/            # Zig driver
ubl-driver-go/             # Go driver
ubl-driver-python/         # Python driver (PyO3/Nuitka compiled modules)
ubl-driver-js/             # JS/TS driver (Node.js)
ubl-driver-java/           # Java driver
ubl-driver-kotlin/         # Kotlin driver
ubl-driver-dotnet/         # C#/.NET driver
ubl-driver-swift/          # Swift driver
ubl-driver-dart/           # Dart driver
ubl-driver-ruby/           # Ruby driver
ubl-driver-php/            # PHP driver
ubl-driver-scala/          # Scala driver
ubl-driver-haskell/        # Haskell driver
ubl-driver-elixir/         # Elixir driver
ubl-driver-r/              # R driver
ubl-driver-lua/            # Lua driver
ubl-driver-ada/            # Ada driver
ubl-driver-docker/         # Docker driver
proto/                     # Protocol Buffers schema (single source of truth)
```

## How UDP (UBL Driver Protocol) Works

Each driver is a native executable that speaks length-delimited protobuf over stdin/stdout:

```
UBL Core → HandshakeRequest          → Driver
UBL Core ← HandshakeResponse          ← Driver
UBL Core → ConfigureRequest           → Driver
UBL Core ← ConfigureResponse          ← Driver
UBL Core → Action                     → Driver  (repeated)
UBL Core ← ActionResult               ← Driver  (repeated)
UBL Core → Empty (shutdown)           → Driver
Driver exits
```

The `.proto` file at `proto/ubl-driver.proto` is the single source of truth. Code generation for every driver language produces client stubs (for UBL Core in Rust via prost) and server stubs (for each driver in its native language).

## Conventions (hardened — ported from legacy repo)

- **Zero test code in production.** All tests go in separate test crates.
- **Lint**: `cargo clippy --all-targets -- -D warnings` — must pass before any commit.
- **Format**: `cargo fmt --all`.
- **No `#[allow(dead_code)]`** — ever. Dead code is deleted.
- **No `#[allow(unused)]`** — ever.
- **No `#[allow(unused_imports)]`** — ever.
- **No interior mutability for architecture reasons** — if the trait signature is wrong, change it.
- **No unwrap** in library code. CLI and tests may use `.expect()` with a descriptive message.
- **No unreachable!()** in production paths.
- **All unsafe blocks** must have `// Safety:` comments justifying every invariant.
- **All public types** must derive `Debug`.
- **All public functions** must have doc comments describing arguments, return values, and panics.
- **Every field** in conversion functions must be populated. No "we'll handle that later".
- **No todo!() or unimplemented!()** in production code.
- **No "_" variable name** for important values. Every binding has a purpose.
- **All error paths** must be handled, not swallowed. No `unwrap_or(false)` on failed calls.
- **Verify**: compile + clippy + test after every change.
- **No shortcuts in the architecture**: If the contract doesn't match the runtime requirement, change the CONTRACT. Not the implementation.
- **All drivers are native executables** — no WASM components, no WIT schemas, no wasmtime.
- **All drivers speak protobuf over stdin/stdout** — this is the universal contract.

## The Four Enforcement Layers

Every change must pass all four layers:

### Layer 1 — Static Analysis (Pre-Commit)
- `cargo clippy --all-targets -- -D warnings`: ZERO warnings
- `cargo fmt --all`: clean formatting
- `cargo check --all-targets`: clean compilation
- No dead_code/unused annotations
- No unwrap in library code
- No unreachable!() in production paths

### Layer 2 — Architecture Review (Design)
- Every design decision documented and justified
- Alternatives considered and rejected with reasons
- No "we'll fix it later" thinking
- If the trait/contract doesn't fit, change the trait/contract, not the implementation
- No papering over architectural mismatches with interior mutability

### Layer 3 — Testing (Verification)
- All tests must pass
- Edge cases explicitly tested
- Error paths tested (not just happy paths)
- Cross-language FFI scenarios tested where applicable

### Layer 4 — Audit (Review)
- Every `unsafe` block has `// Safety:` comment
- Every public function is documented
- No secret/undocumented behavior
- All invariants explicitly stated

## Protocol Conformance Test

Every driver must pass the protocol conformance test suite:

1. **Handshake**: Send `HandshakeRequest` → expect `HandshakeResponse` with `success=true`
2. **Configure**: Send `ConfigureRequest` → expect `ConfigureResponse` with `success=true`
3. **Simple action**: Send an action that produces a known output → verify `ActionResult.exit_code=0`
4. **Failing action**: Send an action that should fail → verify `ActionResult.exit_code!=0`
5. **Multiple actions**: Send 5 actions sequentially → verify all complete in order
6. **Empty input**: Send action with no inputs → verify correct handling
7. **Large output**: Send action that produces >1MB stdout → verify complete output
8. **Shutdown**: Send `Empty` → verify driver exits cleanly within timeout
9. **Invalid input**: Send malformed data → verify driver handles gracefully (or disconnects)
10. **Concurrent actions** (for multiplex drivers): Send 3 actions simultaneously → verify independent results

## Current status

### Completed
- Extensive architectural research across 6 domains:
  - Protobuf over stdin/stdout for 20+ languages (verified each language's capability)
  - Nix CAS store internals (NAR format, SQLite schema, GC algorithm, binary cache protocol)
  - Build system architectures (Bazel Skyframe, Buck2 DICE, tup DAG, Make, Ninja, CMake, Meson, Pants, Please, SCons, Nix)
  - Cross-language FFI detection (20 language pairs, static pattern scanning, action graph representation)
  - Filesystem monitoring (inotify, FSEvents, ReadDirectoryChangesW, tup FUSE, Watchman, notify crate)
  - Revolutionary IDE features (10 killer features requiring action graph)

### In progress
- Repo scaffolding (Phase 0)
- AGENTS.md, ARCHITECTURE.md, ROADMAP.md, DESIGN_DECISIONS.md, RULES.md

### Pending
- Phase 0: Cargo init, .proto schema, protobuf codegen, CI setup
- Phase 1: CAS store (content-addressed file store, SQLite, GC)
- Phase 2: Action graph + scheduler
- Phase 3: UDP driver protocol + reference driver
- Phase 4: Filesystem watcher
- Phase 5: Additional native drivers
- Phase 6: FFI edge detection
- Phase 7: Remote caching
- Phase 8: Prism IDE BGSP integration
- Phase 9: 15 shim drivers

## Key files

| File | Purpose |
|------|---------|
| `proto/ubl-driver.proto` | Single source of truth for UDP protocol |
| `ubl-core/src/cas/store.rs` | Content-addressed store implementation |
| `ubl-core/src/graph/action.rs` | Action graph data structures |
| `ubl-core/src/driver/manager.rs` | Driver subprocess lifecycle management |
| `ubl-core/src/watcher/mod.rs` | Filesystem watcher (notify crate) |
| `ubl-core/src/scheduler/mod.rs` | Build scheduler / executor |
| `AGENTS.md` | AI coordination context (this file) |
| `ARCHITECTURE.md` | Full technical architecture document |
| `DESIGN_DECISIONS.md` | Every design choice with alternatives |
| `ROADMAP.md` | Phased implementation plan |
| `RULES.md` | Zero-compromise rules |

## Relevant directories

| Directory | Purpose |
|-----------|---------|
| `proto/` | Protocol Buffers schema |
| `ubl-core/src/` | Core build engine source |
| `ubl-driver-*/` | Per-language driver implementations |
| `.opencode/` | OpenCode AI configuration |
| `.github/` | GitHub Actions CI/CD |
