# UBL Design Decisions — Every Choice Justified

> **Purpose:** Every architectural decision in UBL is documented here with alternatives considered, rejected, and the rationale for the chosen approach. No decision is made by accident or convention.

---

## D1. Transport: Protobuf over stdin/stdout

**Status:** ✅ Chosen

**Alternatives considered:**

| Alternative | Why Rejected |
|-------------|-------------|
| **gRPC** | Requires HTTP/2 — cannot run over stdin/stdout without h2c over a duplex pipe. Adds enormous complexity (HTTP/2 framing, headers, flow control). |
| **Cap'n Proto** | Has built-in RPC but fewer language implementations. No official support for Lua, R, Ada, Zig. The RPC mode requires network setup, not pipes. |
| **FlatBuffers** | No built-in RPC or delimited framing. Far fewer language implementations. Larger binary size for small messages. |
| **CBOR / MessagePack** | Schemaless — no code generation, no type safety, no schema evolution guarantees. |
| **JSON-RPC** | Schemaless, text format (slow), no codegen, no type safety, larger message sizes. The only advantage (debuggability) is not worth the downsides. |

**Why protobuf wins:**
- Native/official codegen for **19/22** target languages
- Length-delimited framing is standardized (varint-prefixed) and used by TensorFlow Serving, gRPC-Web, MCP
- Strong schema guarantees with backward-compatible evolution
- Binary wire format (fast, compact)
- Deterministic encoding (given same schema, same message = same bytes) — important for content-addressing

---

## D2. Framing: Varint-Prefixed (not Fixed 4-byte)

**Status:** ✅ Chosen

**Alternatives considered:**
- **Fixed 4-byte big-endian length** (used by Bazel's persistent worker protocol, tokio's `length_delimited`)
- **Fixed 4-byte little-endian length**

**Why varint wins:**
- Matches Java's `writeDelimitedTo`/`parseDelimitedFrom`, which is the de facto standard for delimited protobuf
- Varint encoding is space-efficient for small messages (1 byte for messages < 128 bytes)
- Libraries in Rust (prost), Go (protodelim), C# (Google.Protobuf), and C/C++ (libprotobuf) all use varint natively
- Can represent messages up to 2^28 bytes (268MB) in 5 bytes

**Risk:** Not all languages have built-in varint-prefixed framing (see per-language table in ARCHITECTURE.md). For languages without built-in support, we implement a ~10-line varint encoding/decoding function.

---

## D3. Content Store: Per-File CAS (not Nix NAR)

**Status:** ✅ Chosen

**Alternatives considered:**

| Alternative | Why Rejected |
|-------------|-------------|
| **Nix NAR** | Sequential parsing (no index — O(n) to find a file). Memory use ~2x archive size (NixOS/nix#13944). Padding to 8-byte alignment wastes space. Entire store path is one blob — cannot deduplicate identical files across outputs. |
| **Git object store** | Per-object zlib compression adds overhead. Pack files add complexity. Git objects are optimized for version control (deltas), not build caching (random access). |
| **IPFS / IPLD** | Block-level deduplication is too granular for build outputs. Heavy dependency (entire IPFS stack). Peer-to-peer distribution isn't needed for local/cloud caching. |
| **Docker layer model** | Layers are deltas (filesystem changes), not complete snapshots. Complex dependency model (layer inheritance). |

**Why per-file CAS wins:**
- O(1) file access by hash
- Identical files across different outputs are automatically deduplicated
- Directory manifests are small JSON with sorted entries → deterministic hashing
- Remote cache can fetch individual files (not entire archives)
- Simple to implement, debug, and inspect

**Inspired by:** Bazel's CAS (same concept, simpler implementation).

---

## D4. Store Database: SQLite (not custom format)

**Status:** ✅ Chosen

**Alternatives considered:**
- **Custom flat-file database**: Faster for simple lookups, but lacks query capability, referential integrity, and concurrent access safety.
- **LMDB** (Lightning Memory-Mapped Database): Very fast, but adds a dependency and doesn't provide SQL query capability.
- **sled** (Rust embedded DB): Similar to LMDB, but less battle-tested than SQLite.

**Why SQLite wins:**
- Battle-tested (used by Nix, Firefox, Android, iOS)
- Transactional (ACID) — safe for concurrent builds
- SQL queries enable complex analytics (e.g., "find all actions that took >10s")
- Referential integrity via foreign keys
- Zero-configuration — no server, no setup
- Single file — easy to backup, inspect, and debug

---

## D5. Garbage Collection: Mark-Sweep (not Reference Counting)

**Status:** ✅ Chosen

**Alternatives considered:**
- **Reference counting**: Simple but cannot handle cycles (e.g., A → B → A). Requires weak references and cycle detection.
- **Generational**: More complex. Not necessary for a build cache.
- **No GC / manual**: Would require users to manage cache manually — unacceptable.

**Why mark-sweep wins:**
- Handles cycles in the artifact dependency graph
- Proven in Nix (same algorithm)
- GC roots are explicit and user-controllable
- Sweep phase can be deferred (run during idle time)

---

## D6. File Watcher: notify crate (not FUSE, not Watchman)

**Status:** ✅ Chosen

**Alternatives considered:**

| Alternative | Why Rejected |
|-------------|-------------|
| **tup FUSE** | Adds 30-70% overhead to ALL file operations. Requires FUSE kernel module (Linux) or macFUSE (macOS). Cannot use in many CI environments. The correctness benefit (no event loss) can be achieved with careful buffer management + periodic full rescan. |
| **Watchman** | Persistent daemon with deployment complexity. Must install, configure, and maintain Watchman. Its own database adds memory overhead. Socket-based JSON-RPC protocol adds complexity. Used by Buck2 at Meta but overkill for a build system that wants to be simple and self-contained. |
| **Direct inotify/FSEvents/RDCW** | Would require writing platform-specific code for each OS. The notify crate already wraps these with a clean Rust API. |

**Why notify crate wins:**
- Cross-platform: inotify (Linux), FSEvents (macOS), ReadDirectoryChangesW (Windows), kqueue (BSD)
- Well-maintained Rust crate (3,300+ GitHub stars)
- `notify-debouncer-full` provides built-in event coalescing
- No external dependencies, daemons, or kernel modules
- Falls back to polling if native APIs fail or overflow

---

## D7. Incrementality: Skyframe + DICE + tup (Hybrid)

**Status:** ✅ Chosen

**Alternatives considered:**

| Alternative | Why Not Used Alone |
|-------------|-------------------|
| **Bazel Skyframe** (bottom-up invalidation only) | Requires full `stat()` scan of all inputs on startup. Doesn't have early cutoff (if recomputation produces same value, downstream nodes are still checked). |
| **Buck2 DICE** (versioned key-value graph + early cutoff) | Excellent but designed for a JVM/Starlark world. Our Rust-native implementation can be simpler and more performant. |
| **tup DAG** (file-level optimal rebuild) | Proven correct for modified-file case, but doesn't support content addressing or action-level caching. |

**Why hybrid wins:**
- **Startup**: Use file watcher (notify) instead of full stat() scan (Skyframe limitation)
- **Incrementality**: Bottom-up invalidation from changed files (Skyframe)
- **Early cutoff**: If recomputation produces same hash, stop (DICE)
- **Granularity**: File-level dependency tracking (tup)
- **Implementation**: Rust-native, no JVM, no Starlark interpreter

---

## D8. Cross-Language FFI Detection: Static Pattern Scanning

**Status:** ✅ Chosen

**Alternatives considered:**
- **Explicit declaration only** (user must list FFI deps in build file): Error-prone, users forget. Misses >50% of FFI edges.
- **Dynamic tracing** (LD_PRELOAD/strace during test): Only works at runtime, cannot predict build-time dependencies.
- **Whole-program analysis** (like CodeQL): Too heavy for a build system's dependency resolution.

**Why static pattern scanning wins:**
- Catches >90% of FFI edges with simple tree-sitter queries
- No additional build step — runs during graph construction
- Convention-based patterns are well-documented for each language pair
- Can be supplemented with explicit declarations for edge cases

**Implementation:** Each query returns (source_file, target_symbol, edge_type). Edges are injected into the action graph during construction.

---

## D9. Language-Agnostic Core

**Status:** ✅ Chosen (fundamental design principle)

**Decision:** UBL core knows nothing about any programming language. It only manages targets, actions, artifacts, and hashes. All language-specific logic lives in driver executables.

**Why this is revolutionary:**
- Adding a new language = writing a driver that implements 5 protobuf RPCs
- No language-specific rules baked into the core (unlike Bazel's Java/Skylark rules)
- The .proto schema is the universal contract — change it once, regenerate all drivers
- Enables community-contributed drivers without changing UBL itself

**Consequence:** UBL's core binary is small (<10MB), fast to compile, and language-agnostic. The "polyglot" claim is proven by the driver ecosystem, not the core.

---

## D10. No WASM

**Status:** ✅ Chosen (critical lesson from legacy architecture)

**Why we abandoned WASM:**
- WASM components require nightly Rust (`-Z build-std`, `RUSTC_BOOTSTRAP=1`)
- wasmtime is a heavy dependency (10MB+ binary, complex runtime)
- WIT serialization is lossy (cannot represent all types cleanly)
- WASM adds sandboxing overhead for no benefit (we trust our drivers)
- 21 build pipelines for WASM components (one per language) vs 1 build per native driver
- WASM component tooling is immature for most languages (Dart, Haskell, Ada, Elixir, Scala, Ruby, PHP, Java, R, Lua needed Rust shims anyway)
- Protobuf over stdin/stdout is simpler, faster, and more portable

**What we do instead:** Each driver is a native executable in its own language. Compilation to a binary is handled by each language's standard toolchain (rustc, go build, gcc, etc.).

---

## D11. Sandboxing: None in v1

**Status:** ⏳ Deferred to v2

**Rationale:**
- Drivers are first-party code we ship and trust (MIT open-source)
- UBL does NOT run untrusted third-party build code (unlike Nix which builds from source)
- Adding sandboxing (landlock, seatbelt, AppContainer) is straightforward per-platform
- Sandboxing adds complexity, performance overhead, and platform-specific code
- If sandboxing is needed, it's added as an optional layer, not a requirement

**Future approach:**
- Linux: landlock LSM (since kernel 5.13) — lightweight, no namespace overhead
- macOS: sandbox-exec (Seatbelt profiles)
- Windows: AppContainer

---

## D12. Remote Cache: HTTP REST (not gRPC REAPI)

**Status:** ✅ Chosen

**Alternatives considered:**
- **gRPC REAPI** (Bazel/Buck2 protocol): Complex, requires protobuf service definitions, server-side streaming. More features than we need.
- **Nix binary cache protocol**: Designed for NARs, not individual files. HTTP-based but with narinfo format specific to Nix.

**Why simple HTTP wins:**
- GET/PUT/HEAD for CAS entries is trivially implementable
- Content-addressed = trustless (hash verifies content)
- Any HTTP server can be a cache (nginx, S3, GCS, Cloudflare R2)
- No signatures, no authentication required (optional but not needed for correctness)
- Compatible with standard CDNs and caching proxies

---

## D13. Protocol Versioning: Proto3 with Backward Compatibility

**Status:** ✅ Chosen

**Decision:** UDP protocol version is negotiated during Handshake. UBL sends its protocol version, driver responds with its supported version. If versions mismatch, UBL can either adapt or reject.

**Schema evolution rules (proto3):**
- Adding new fields: backward-compatible (old code ignores unknown fields)
- Removing fields: use field reservation
- Changing field types: break compatibility — must bump protocol version
- Adding new messages: always compatible

---

## D14. License Split: UBL (MIT) + Prism (Proprietary)

**Status:** ✅ Chosen

**Rationale:**
- UBL (compiler/builder): MIT open-source. Encourages adoption, contributions, and community driver development.
- Prism (IDE): Proprietary. The IDE is the monetization layer. Its killer features (cross-language refactoring, build prediction, action graph explorer) require UBL's action graph but are value-add products.
- Clean license boundary: UBL has no Prism dependencies. Prism depends on UBL's BGSP (Build Graph Server Protocol).
- The MIT license on UBL means anyone can build their own IDE on top of it — but they won't have the deep integration Prism provides.

---

## D15. Driver Implementation Languages: Native in Each Language

**Status:** ✅ Chosen

**Decision:** Each driver is implemented in its target language, using that language's native protobuf runtime.

**Why NOT "write all drivers in Rust with domain logic":**
- A Rust driver that wraps `javac` adds no value — it's a shell around `javac`
- Native drivers benefit from the language's own toolchain, error messages, and ecosystem
- Community contributions are more natural ("I want to write a Ruby driver in Ruby, not Rust")
- Protobuf codegen exists for every language — there's no technical barrier
- The 10-20 lines of framing code for varint-prefixed messages is trivial in any language

**The only challenging languages** (Zig, Haskell, R, Lua, Ada) have protobuf libraries — they just require manual framing. These are still implemented natively, not shimmed through Rust.

---

## D16. Monorepo Structure: Workspace per Component

**Status:** ✅ Chosen

**Decision:** Each driver is a separate crate (`ubl-driver-rust`, `ubl-driver-python`, etc.). The core is `ubl-core`. All live in a single Cargo workspace.

**Why:**
- Shared dependency resolution (single Cargo.lock)
- Single `cargo test` runs all tests
- Easy cross-crate refactoring
- Drivers can depend on core types (Digest, Action, etc.)
- But each driver is a standalone binary — no coupling at runtime

---

## D17. Concurrent Action Execution: Tokio-based

**Status:** ✅ Chosen

**Decision:** The scheduler uses tokio's async runtime for concurrent action execution.

**Why:**
- Tokio is the standard Rust async runtime
- Actions are inherently I/O-bound (waiting for subprocesses, network for remote cache)
- Async enables concurrent execution of independent actions without OS thread overhead
- Driver subprocesses are managed via `tokio::process::Command`

**Resource management:**
- `--jobs` flag controls maximum concurrent local actions (default: number of CPUs)
- Pools for I/O-heavy vs CPU-heavy actions
- Memory-aware scheduling (link steps are memory-heavy)
