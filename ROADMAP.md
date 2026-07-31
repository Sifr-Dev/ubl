# UBL Roadmap — Phased Implementation Plan

> **Total estimated effort:** 8-12 weeks to Phase 5 (all native drivers working). Phases 0-5 are the "UBL is usable" milestone. Phases 6-9 add advanced features.

---

## Phase 0 — Scaffolding (3-5 days)

**Goal:** Project skeleton, CI, and the .proto schema.

### Tasks
- [ ] `cargo new` the workspace in `~/programming/ubl/`
- [ ] Create Cargo workspace with `ubl-core` member
- [ ] Write `proto/ubl-driver.proto` — the complete UDP schema
- [ ] Set up prost-build in `ubl-core/build.rs` for protobuf codegen
- [ ] Create `.opencode/` configuration:
  - [ ] `.opencode/opencode.json` (load AGENTS.md as instructions)
  - [ ] `.opencode/skills/no-compromises/SKILL.md` (zero-compromise mandate)
  - [ ] `.opencode/skills/ubl-coordination/SKILL.md` (coordination skill)
- [ ] Write `AGENTS.md`, `ARCHITECTURE.md`, `DESIGN_DECISIONS.md`, `ROADMAP.md`, `RULES.md`
- [ ] Write `README.md` and `CONTRIBUTING.md`
- [ ] Write `LICENSE` (MIT)
- [ ] Write `.gitignore`
- [ ] Set up `.github/workflows/ci.yml`:
  - `cargo check --all-targets`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo fmt --all --check`
  - `cargo test`
- [ ] Create `ubl-core/src/lib.rs` with basic module structure

### Deliverables
```
ubl/
├── proto/
│   └── ubl-driver.proto
├── ubl-core/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── cas/        (empty modules)
│       ├── graph/
│       ├── scheduler/
│       ├── watcher/
│       ├── driver/
│       └── cli/
├── .opencode/
│   ├── opencode.json
│   └── skills/
│       ├── no-compromises/SKILL.md
│       └── ubl-coordination/SKILL.md
├── .github/
│   └── workflows/
│       └── ci.yml
├── AGENTS.md
├── ARCHITECTURE.md
├── DESIGN_DECISIONS.md
├── ROADMAP.md
├── RULES.md
├── CONTRIBUTING.md
├── README.md
├── LICENSE
├── .gitignore
├── Cargo.toml (workspace root)
└── rustfmt.toml
```

---

## Phase 1 — Content-Addressed Store (1 week)

**Goal:** `UBL_STORE` with read/write, hashing, SQLite metadata, and GC.

### Tasks
- [ ] `ubl-core/src/cas/store.rs`:
  - [ ] `CasStore::new(path)` — initialize or open store
  - [ ] `store.put(data: &[u8]) -> Digest` — write file, return SHA-256
  - [ ] `store.get(digest: &Digest) -> Vec<u8>` — read file by hash
  - [ ] `store.has(digest: &Digest) -> bool` — check existence
  - [ ] `store.put_directory(entries: &[DirEntry]) -> Digest` — create directory manifest
  - [ ] `store.get_directory(digest: &Digest) -> Vec<DirEntry>` — read directory manifest
- [ ] `ubl-core/src/cas/db.rs`:
  - [ ] SQLite schema creation (artifacts, refs, directory_entries, actions, action_file_deps, roots)
  - [ ] Insert/lookup artifact metadata
  - [ ] Reference counting (add_ref, remove_ref)
- [ ] `ubl-core/src/cas/gc.rs`:
  - [ ] Mark-sweep garbage collection
  - [ ] Root management (add_root, remove_root, list_roots)
  - [ ] GC trigger (manual via `ubl gc`, automatic on threshold)
- [ ] `ubl-core/src/digest.rs`:
  - [ ] `Digest` struct (hash: [u8; 32], size: u64)
  - [ ] SHA-256 computation via `sha2` crate
  - [ ] Hex encoding/decoding
  - [ ] Protobuf Digest conversion
- [ ] CLI commands:
  - [ ] `ubl store put <file>` — hash and store a file
  - [ ] `ubl store get <hash>` — retrieve a file
  - [ ] `ubl store info <hash>` — show metadata
  - [ ] `ubl gc` — run garbage collection
  - [ ] `ubl gc --dry-run` — show what would be deleted

### Tests
- [ ] Put and retrieve a file → hash matches
- [ ] Put same content twice → same hash (dedup test)
- [ ] Directory manifest → put entries, retrieve, verify ordering
- [ ] GC with no roots → all deleted
- [ ] GC with root → root and refs preserved
- [ ] Concurrent put/get from multiple threads

---

## Phase 2 — Action Graph + Scheduler (1 week)

**Goal:** Build a DAG of actions, execute them in topological order with caching.

### Tasks
- [ ] `ubl-core/src/graph/action.rs`:
  - [ ] `Action` struct (action_hash, mnemonic, inputs, outputs, command, env, platform)
  - [ ] `ActionNode` enum: Cached, Pending, Running, Failed
  - [ ] `Edge` struct (from, to, edge_type)
  - [ ] `ActionGraph` struct (nodes, edges, inverse index)
  - [ ] `graph.resolve_digest(&self) -> ActionHash` — compute cache key
  - [ ] `graph.add_action(action) -> Result<ActionHash>`
  - [ ] `graph.get_dep_chain(hash) -> Vec<ActionHash>` — reverse deps
- [ ] `ubl-core/src/graph/builder.rs`:
  - [ ] Build action graph from targets
  - [ ] File-level dependency scanning
  - [ ] Input hashing (compute content hashes for all input files)
- [ ] `ubl-core/src/scheduler/mod.rs`:
  - [ ] Topological sort of actions
  - [ ] Action cache check (check `act/` directory)
  - [ ] Execute action: spawn driver, send Action, receive ActionResult
  - [ ] Cache result: store outputs in CAS, record in actions table
  - [ ] `--jobs` parallelism control
  - [ ] Error handling and reporting
- [ ] `ubl-core/src/cli/build.rs`:
  - [ ] `ubl build <targets...>` — basic build command
  - [ ] Read action graph from config file
  - [ ] Execute build, report results

### Tests
- [ ] Single action → cache miss → execute → cache hit on re-run
- [ ] Two independent actions → execute in parallel
- [ ] Chain: A→B (B depends on A output) → correct order
- [ ] Action failure → proper error reporting
- [ ] Cache invalidation: change input → hash changes → action re-executes
- [ ] Large number of actions (1000+) → topological sort works

---

## Phase 3 — UDP Driver Protocol + Reference Driver (1 week)

**Goal:** Drivers can be spawned, communicated with via protobuf, and execute build actions.

### Tasks
- [ ] `ubl-core/src/driver/manager.rs`:
  - [ ] `DriverManager` struct (cache of running driver processes)
  - [ ] `manager.spawn(mnemonic) -> Result<DriverHandle>` — find & spawn driver
  - [ ] `manager.execute(handle, action) -> Result<ActionResult>` — send action, get result
  - [ ] `manager.shutdown(handle)` — graceful shutdown
  - [ ] `manager.cache_driver(mnemonic)` — reuse a persistent driver
  - [ ] Driver discovery (search PATH for `ubl-driver-<mnemonic>`)
- [ ] `ubl-core/src/driver/transport.rs`:
  - [ ] Protobuf message framing (varint-prefixed length-delimited)
  - [ ] Async read/write on stdin/stdout pipes
  - [ ] Timeout handling
- [ ] `ubl-driver-rust/` (reference driver):
  - [ ] Protobuf message types (via prost-build)
  - [ ] `main.rs`: stdin/stdout loop — read HandshakeRequest → respond → loop on Action
  - [ ] Handshake implementation
  - [ ] Configure implementation
  - [ ] Action execution: parse arguments, invoke `rustc` with staged inputs
  - [ ] Output capture: hash outputs, return ActionResult
  - [ ] Protocol conformance test suite (10 tests defined in AGENTS.md)
- [ ] `ubl-core/src/driver/registry.rs`:
  - [ ] Built-in driver paths
  - [ ] User-installed driver discovery
  - [ ] Driver capability query

### Tests
- [ ] Protocol conformance tests (all 10) on `ubl-driver-rust`
- [ ] Handshake → configure → action → shutdown cycle
- [ ] Persistent driver sends 10 actions without restart
- [ ] Driver crash → error recovery in DriverManager
- [ ] Large output (>1MB) → complete capture
- [ ] Timeout → clean shutdown

---

## Phase 4 — Filesystem Watcher (3-4 days)

**Goal:** `ubl watch` — continuous builds triggered by file changes.

### Tasks
- [ ] `ubl-core/src/watcher/mod.rs`:
  - [ ] `Watcher` struct wrapping `notify` crate
  - [ ] `watcher.watch(paths: &[Path])` — start watching directories
  - [ ] `notify-debouncer-full` integration with adaptive window
  - [ ] Event coalescing and deduplication
  - [ ] Rename pairing (MOVED_FROM + MOVED_TO → single "renamed" event)
- [ ] `ubl-core/src/watcher/invalidator.rs`:
  - [ ] Inverse dependency index (HashMap<Path, HashSet<ActionHash>>)
  - [ ] Trie for directory-level prefix matching
  - [ ] Path → actions invalidation
  - [ ] Overflow recovery (full rescan)
- [ ] `ubl-core/src/cli/watch.rs`:
  - [ ] `ubl watch` — continuous build mode
  - [ ] Initial full scan → watch → on change: invalidate → rebuild
  - [ ] Status display (what changed, what's building, timing)
  - [ ] Signal handling (Ctrl+C → flush events → shutdown)

### Tests
- [ ] Create file → watcher detects → action invalidated → rebuilds
- [ ] Modify file → hash changes → rebuild
- [ ] Delete file → action invalidated → appropriate error handling
- [ ] Rename file → paired event → correct invalidation
- [ ] Burst (100 files in 1s) → debouncing → single rebuild
- [ ] Overflow simulation → full rescan triggered

---

## Phase 5 — Additional Native Drivers (1 week per driver)

**Goal:** Native drivers for the most common languages.

### Priority Order

| Driver | Language | Effort | Complexity |
|--------|----------|--------|------------|
| `ubl-driver-c` | C (via gcc/clang) | 2 days | Low — single compilation unit model |
| `ubl-driver-cxx` | C++ (via g++/clang++) | 2 days | Low — similar to C driver |
| `ubl-driver-zig` | Zig (via `zig build`) | 3 days | Low — Zig has simple build model |
| `ubl-driver-go` | Go (via `go build`) | 3 days | Medium — package-level compilation |
| `ubl-driver-python` | Python (PyO3/Nuitka) | 5 days | Medium — bytecode compilation, module packaging |
| `ubl-driver-js` | JS/TS (via esbuild/tsc) | 3 days | Medium — bundling, type-checking |

### Implementation Pattern (same for each driver)
1. Create `ubl-driver-<lang>/` crate
2. Add prost-build to generate protobuf types from `ubl-driver.proto`
3. Implement `main.rs`: stdin/stdout protobuf loop
4. Implement Handshake: return name, version, capabilities
5. Implement Configure: receive options
6. Implement Action: parse arguments, invoke compiler, capture outputs
7. Package as standalone binary

### Protocol Conformance
Every driver must pass the full conformance test suite before being considered complete:
1. Handshake → success
2. Configure → success
3. Simple action → exit_code=0, correct outputs
4. Failing action → exit_code!=0, error output
5. Multiple actions → sequential correctness
6. Empty input → graceful handling
7. Large output → complete capture
8. Shutdown → clean exit
9. Invalid input → graceful handling
10. (Multiplex) Concurrent actions → independent results

---

## Phase 6 — FFI Edge Detection (1 week)

**Goal:** Automatically detect cross-language FFI boundaries and inject them into the action graph.

### Tasks
- [ ] `ubl-core/src/graph/ffi.rs`:
  - [ ] FFI pattern definitions (per language pair)
  - [ ] Tree-sitter based source scanning
  - [ ] Symbol extraction (function names, library names)
  - [ ] Edge generation (FFIExport, FFIImport)
- [ ] Tree-sitter queries for each language:
  - [ ] Rust: `#[no_mangle]`, `extern "C"`, `#[pyfunction]`, `#[link]`
  - [ ] Python: `ctypes.*`, `cffi.*`, `import .* from .* (Rust shared libs)`
  - [ ] Go: `import "C"`, `//export` comments
  - [ ] C/C++: header includes that match other-language targets
  - [ ] Java: `native` keyword, `System.loadLibrary`
  - [ ] etc.
- [ ] Graph integration:
  - [ ] Inject FFI edges during graph construction
  - [ ] Cross-language cycle detection
  - [ ] Cross-language dependency resolution (proper build ordering)
- [ ] CLI: `ubl query ffi <target>` — show FFI edges for a target

---

## Phase 7 — Remote Caching (3-4 days)

**Goal:** Share cached build artifacts between developers and CI.

### Tasks
- [ ] `ubl-core/src/cas/remote.rs`:
  - [ ] HTTP client for remote cache (GET, PUT, HEAD for CAS entries)
  - [ ] Action cache remote lookup
  - [ ] Concurrent upload/download
  - [ ] Retry logic, timeout, error handling
- [ ] `ubl build --remote-cache=<url>`:
  - [ ] On cache miss: execute locally, upload result to remote
  - [ ] On remote cache hit: download and materialize locally
- [ ] Server implementation (optional, or use any HTTP server):
  - [ ] Simple HTTP server binary `ubl-cache-server`
  - [ ] Basic auth optional
  - [ ] S3/GCS/R2 backend support

---

## Phase 8 — Prism BGSP Integration (2-3 weeks)

**Goal:** Expose UBL's action graph to the Prism IDE via the Build Graph Server Protocol.

### Tasks
- [ ] BGSP protocol definition (protobuf or JSON)
- [ ] `ubl daemon` — persistent process with BGSP server
- [ ] Real-time build event streaming
- [ ] Action graph queries (reverse deps, action details, cache status)
- [ ] Watchman-like file watching integration
- [ ] Prism-side client implementation (separate repo)

---

## Phase 9 — 15 Shim Drivers (2-3 weeks)

**Goal:** Support for all remaining languages: Dart, Haskell, Ada, Elixir, Scala, Ruby, PHP, Java, R, Lua, Docker, .NET, Swift, Kotlin.

### Strategy
Each driver wraps the language's existing toolchain:
- **Dart**: `dart compile` or `dart2native`
- **Haskell**: `ghc -c` per module
- **Ada**: `gnatmake` per unit
- **Elixir**: `elixirc` per module
- **Scala**: `scalac` per source set
- **Ruby**: `ruby -c` (syntax check) + `gem build` for packaging
- **PHP**: `php -l` (lint) + packaging
- **Java**: `javac` per source set
- **R**: `R CMD INSTALL` per package
- **Lua**: `luac` per file
- **Docker**: `docker build` per container image
- **.NET**: `dotnet build` per project
- **Swift**: `swiftc` per module
- **Kotlin**: `kotlinc` per source set

### Implementation
Each follows the same pattern:
1. Protobuf stubs (via language's protobuf runtime)
2. Handshake implementation
3. Action execution: invoke toolchain, capture outputs
4. Package as standalone executable

---

## Release Milestones

| Milestone | Phases | Timeline | What Works |
|-----------|--------|----------|------------|
| **M1: Core** | 0-2 | 2.5 weeks | CAS store, action graph, scheduler, `ubl build` for a single action |
| **M2: Rust + C** | 3-5 | 4 weeks | Full build pipeline for Rust and C projects with caching and watch mode |
| **M3: Polyglot** | 5-6 | 6 weeks | 6 native drivers working; FFI edge detection for Rust↔C↔Python↔Go↔JS |
| **M4: Remote** | 7 | 6.5 weeks | Remote caching between developers and CI |
| **M5: IDE** | 8 | 9 weeks | Prism can connect to UBL daemon, show action graph |
| **M6: Complete** | 9 | 12 weeks | All 21 drivers working, full polyglot support |
