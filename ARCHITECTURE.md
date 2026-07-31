# UBL Architecture — Complete Technical Specification

> **Note:** This document captures the full architecture derived from months of research across 6 domains. See `DESIGN_DECISIONS.md` for the rationale behind every choice.

---

## Table of Contents

1. [Transport Layer: UDP](#1-transport-layer-udp-ubl-driver-protocol)
2. [Store Layer: Content-Addressed Store](#2-store-layer-content-addressed-store-cas)
3. [Graph Layer: Action Graph](#3-graph-layer-action-graph)
4. [Monitoring Layer: Filesystem Watcher](#4-monitoring-layer-filesystem-watcher)
5. [Execution Layer: Driver Manager](#5-execution-layer-driver-manager)
6. [Remote Caching](#6-remote-caching)
7. [Build Event Protocol](#7-build-event-protocol)
8. [FFI Edge Detection](#8-ffi-edge-detection)

---

## 1. Transport Layer: UDP (UBL Driver Protocol)

### 1.1 Protocol Choice: Protocol Buffers over stdin/stdout

**Transport:** Each driver is a native subprocess speaking length-delimited protobuf over stdin/stdout.

**Framing:** Standard protobuf length-delimited format — a varint-prefixed message. This is the canonical approach used by TensorFlow Serving, gRPC-Web, and MCP.

```
message := varint32(message_length) + message_bytes
varint32 := base-128 little-endian, max 5 bytes per message (< 2^28 bytes)
```

This format matches Java's `writeDelimitedTo`/`parseDelimitedFrom`, which is the de facto standard for delimited protobuf.

### 1.2 The .proto Schema

The single `.proto` file lives at `proto/ubl-driver.proto`. It defines the full UDP protocol:

```protobuf
syntax = "proto3";
package ubl.udp;

// -- Messages --

message HandshakeRequest {
  uint32 protocol_version = 1;
  string driver_name = 2;
  string driver_version = 3;
}

message HandshakeResponse {
  uint32 protocol_version = 1;
  bool success = 2;
  string error_message = 3;
}

message ConfigureRequest {
  map<string, string> options = 1;
}

message ConfigureResponse {
  bool success = 1;
  string error_message = 2;
}

message Action {
  string action_id = 1;
  string mnemonic = 2;
  repeated string arguments = 3;
  map<string, string> environment = 4;
  repeated Input inputs = 5;
  repeated string output_names = 6;
  repeated string output_directories = 7;
  PlatformRequirements platform = 8;
  bytes salt = 9;
}

message Input {
  string path = 1;
  Digest digest = 2;
  bool is_directory = 3;
}

message PlatformRequirements {
  string os = 1;
  string arch = 2;
  repeated string features = 3;
}

message ActionResult {
  string action_id = 1;
  int32 exit_code = 2;
  string stdout = 3;
  string stderr = 4;
  repeated Output outputs = 5;
  bool cacheable = 6;
  Duration execution_duration = 7;
}

message Output {
  string name = 1;
  Digest digest = 2;
  bool is_executable = 3;
  repeated Digest tree_files = 4;
}

message Duration {
  int64 seconds = 1;
  int32 nanos = 2;
}

message Digest {
  string hash = 1;
  int64 size_bytes = 2;
}

message Empty {}
```

### 1.3 Driver Lifecycle

```
UBL Core                          Driver Process
   │                                   │
   │──── HandshakeRequest ────────────→│
   │←─── HandshakeResponse ────────────│
   │──── ConfigureRequest ────────────→│
   │←─── ConfigureResponse ────────────│
   │                                   │
   │──── Action ──────────────────────→│  (repeated)
   │←─── ActionResult ←───────────────│  (repeated)
   │                                   │
   │──── Empty (shutdown) ────────────→│
   │                                   │  (driver exits)
```

### 1.4 Per-Language Implementation

| Language | Protobuf Library | Has Built-in `writeDelimitedTo`? | Codegen Plugin | Difficulty |
|----------|-----------------|--------------------------------|----------------|------------|
| Rust | `prost` 0.12+ | Yes — `encode_length_delimited` | `protoc-gen-prost` / `prost-build` | Easy |
| Go | `protodelim` (v1.28+) | Yes — `MarshalTo`/`UnmarshalFrom` | `protoc-gen-go` | Easy |
| Java | `com.google.protobuf` | Yes — `writeDelimitedTo`/`parseDelimitedFrom` | `protoc --java_out` | Very Easy |
| C# | `Google.Protobuf` | Yes — `WriteDelimitedTo`/`ParseDelimitedFrom` | `protoc --csharp_out` | Very Easy |
| C++ | `libprotobuf` | Yes — `SerializeDelimitedToZeroCopyStream` | `protoc --cpp_out` | Very Easy |
| C | `libprotobuf-c` | Yes — `SerializeDelimitedToFileDescriptor` | `protoc-gen-c` | Very Easy |
| JS/TS | Protobuf-ES | Yes — `sizeDelimitedEncode`/`sizeDelimitedDecodeStream` | `protoc-gen-es` | Easy |
| Scala | ScalaPB (Java interop) | Via Java interop | `protoc-gen-scala` | Easy |
| Kotlin | Kotlin protobuf | Via Java interop (NOT `kotlinx.serialization.protobuf`) | `protoc-gen-kotlin` | Easy |
| Python | `google.protobuf` | Manual — use `encoder._VarintBytes` or `delimited-protobuf` package | `protoc --python_out` | Moderate |
| Ruby | `google-protobuf` | Manual — implement varint framing | `protoc --ruby_out` | Moderate |
| PHP | `google/protobuf` PECL | Manual — implement varint framing | `protoc --php_out` | Moderate |
| Dart | `protobuf` (pub) | Manual — use `CodedInputStream`/`CodedOutputStream` | `protoc-gen-dart` | Moderate |
| Elixir | `protobuf` (Hex) | Manual — implement varint framing | `protoc-gen-elixir` | Moderate |
| Swift | `SwiftProtobuf` | No (GitHub issue #754, closed WONTFIX) — use NIOProtobuf or manual | `protoc-gen-swift` | Moderate |
| Haskell | `proto-lens` | Manual — use `encodeMessage` + varint | `proto-lens-protoc` | Hard |
| Lua | `lua-protobuf` | Manual — use `pb.buffer`/`pb.slice` | `protoc.lua` | Hard |
| R | `RProtoBuf` | Manual — use `serialize` + varint | No protoc plugin | Hard |
| Zig | `zig-protobuf` | None — full manual implementation | No protoc plugin | Very Hard |
| Ada | `ada-protobuf` | None — full manual implementation | No protoc plugin | Very Hard |

**Key gotchas:**
- **Python**: Use `sys.stdin.buffer`/`sys.stdout.buffer`, NOT `sys.stdin`/`sys.stdout`
- **C/Rust/C++**: Call `_setmode(_fileno(stdout), _O_BINARY)` on Windows
- **Go**: `protodelim.UnmarshalFrom` requires `bufio.Reader` (needs `ByteReader` interface)
- **Kotlin**: Use Java protobuf interop, NOT `kotlinx.serialization.protobuf` (no stream support)
- **Ruby**: `Array#pack('w')` uses BER encoding, not standard varint — implement manually
- **Swift**: No `writeDelimitedTo` in official library — manual or NIOProtobuf

---

## 2. Store Layer: Content-Addressed Store (CAS)

### 2.1 Why Not Nix NAR Format

After deep research, we reject Nix NAR format for these reasons:

| Problem | NAR | Our Approach |
|---------|-----|-------------|
| Parsing | Sequential only — no index; O(n) to find a file | Per-file CAS — O(1) by hash |
| Memory | ~2x archive size in memory (NixOS/nix#13944) | Per-file: O(input size) only |
| Padding | 8-byte alignment wastes space on small files | No padding |
| Dedup | Entire store path is one blob | Per-file: identical files deduplicated |
| Remote fetch | Must download entire NAR for 1 file | Fetch individual files by hash |

**Decision:** Per-file CAS (like Bazel) with Merkle directory manifests.

### 2.2 Store Layout

```
$UBL_STORE/
  cas/                          # Content-addressed files (by SHA-256)
    ab/
      ab34f...                  # First 2 chars = shard directory
    cd/
      cd89a...
  dir/                          # Directory manifests (Merkle trees)
    01/
      0123...                   # JSON: {files: [{name, hash, mode}, ...]}
  act/                          # Action results (cached action outputs)
    45/
      4567...                   # JSON: {action_hash, outputs, exit_code, timing}
  tmp/                          # Scratch space for in-progress builds
  db/
    metadata.sqlite             # SQLite: reference counting, action metadata
```

### 2.3 SQLite Schema

```sql
CREATE TABLE artifacts (
    hash TEXT PRIMARY KEY,
    size INTEGER NOT NULL,
    type TEXT NOT NULL CHECK(type IN ('file', 'directory', 'action_result')),
    refcount INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);

CREATE TABLE refs (
    from_hash TEXT NOT NULL REFERENCES artifacts(hash),
    to_hash TEXT NOT NULL REFERENCES artifacts(hash),
    PRIMARY KEY (from_hash, to_hash)
);

CREATE TABLE directory_entries (
    dir_hash TEXT NOT NULL REFERENCES artifacts(hash),
    name TEXT NOT NULL,
    file_hash TEXT NOT NULL REFERENCES artifacts(hash),
    mode INTEGER NOT NULL DEFAULT 0644,
    PRIMARY KEY (dir_hash, name)
);

CREATE TABLE actions (
    action_hash TEXT PRIMARY KEY,
    result_hash TEXT NOT NULL REFERENCES artifacts(hash),
    exit_code INTEGER NOT NULL,
    stdout_hash TEXT REFERENCES artifacts(hash),
    stderr_hash TEXT REFERENCES artifacts(hash),
    duration_ms INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    input_hashes TEXT NOT NULL,
    command TEXT NOT NULL
);

CREATE TABLE action_file_deps (
    action_hash TEXT NOT NULL REFERENCES actions(action_hash),
    file_hash TEXT NOT NULL REFERENCES artifacts(hash),
    PRIMARY KEY (action_hash, file_hash)
);

CREATE TABLE roots (
    path TEXT UNIQUE NOT NULL,
    artifact_hash TEXT NOT NULL REFERENCES artifacts(hash),
    created_at INTEGER NOT NULL
);
```

### 2.4 Action Cache Key

```
action_hash = SHA-256(
    sorted(inputs: [path:digest, ...]) +
    sorted(args: [...]) +
    sorted(env: [key:value, ...]) +
    platform.os + platform.arch +
    salt
)
```

### 2.5 Garbage Collection

Algorithm: **Mark-sweep from roots** (like Nix)

1. **Mark phase**: Walk all entries in `roots` table. For each root, traverse transitive `refs` to find all reachable artifacts.
2. **Sweep phase**: All artifacts whose `refcount > 0` AND are NOT in the marked set → delete from filesystem and DB.
3. **CLI**: `ubl gc` — run manually or automatically when store exceeds threshold.

---

## 3. Graph Layer: Action Graph

### 3.1 Design

Synthesis of Bazel Skyframe + Buck2 DICE + tup DAG:

- **Hash-identified nodes**: Each action node is identified by its `action_hash` (SHA-256 of inputs + command + env + platform + salt)
- **Single unified graph** (Buck2 DICE pattern): No phased evaluation — targets, configured targets, and actions coexist in one graph
- **Early cutoff** (DICE pattern): If recomputation of a node produces the same hash, downstream nodes are NOT re-evaluated
- **File-level granularity** (tup pattern): Dependencies tracked at individual file level, not target level

### 3.2 Node Types

```
FileNode:
  path: PathBuf
  content_hash: SHA-256
  last_modified: Timestamp

ArtifactNode:
  hash: SHA-256
  is_source: bool
  producing_action: Option<ActionHash>
  consuming_actions: Vec<ActionHash>

ActionNode:
  action_hash: SHA-256
  mnemonic: String
  status: Cached | Pending | Running | Failed(diagnostic)
  deps: Vec<Edge>        # outgoing edges to inputs
  rev_deps: Vec<Edge>    # incoming edges from consumers
```

### 3.3 Edge Types

```
enum DependencyType {
    Input,            // action → file it reads
    Output,           // action → file it produces
    FFIExport,        // action → symbol it exports (cross-language)
    FFIImport,        // action → symbol it consumes (cross-language)
    WeakOptional,     // dependency that may fail at runtime
    ToolDep,          // action → tool/compiler it uses
    OrderOnly,        // must be built first, but changes don't invalidate
}
```

### 3.4 Incremental Recomputation

```
On file change detected:
  1. Update FileNode.content_hash (re-hash file)
  2. If hash unchanged → stop (early cutoff)
  3. If hash changed → invalidate all consuming ActionNodes
  4. For each invalidated ActionNode:
     a. Recompute action_hash from current input hashes
     b. Check action cache (act/): hit → mark Cached, done
     c. Miss → mark Pending
  5. Propagate: if output hashes of an action change, invalidate downstream
  6. Schedule all Pending actions in topological order
```

---

## 4. Monitoring Layer: Filesystem Watcher

### 4.1 Design

**Decision:** Use the `notify` crate (Rust) with `notify-debouncer-full` for debouncing.

**Why not tup FUSE:** FUSE adds 30-70% overhead to all file operations. The correctness benefit can be achieved via careful buffer management + periodic full rescan.

**Why not Watchman:** Watchman is a persistent daemon with deployment complexity. A Rust-native watcher using `notify` is simpler, faster, and more reliable.

### 4.2 Architecture

```
notify crate (inotify/FSEvents/ReadDirectoryChangesW)
    │
    ▼
notify-debouncer-full (200ms window, adaptive)
  - Deduplicates identical events
  - Handles rename pairing
  - Extends window during bursts (>50 events/100ms)
    │
    ▼
Path → Action invalidator
  - HashMap<Path, HashSet<ActionHash>> — inverse dependency index
  - Trie for directory-level prefix matching
    │
    ▼
Dirty action queue
  - Actions sorted by topological level
  - Batched for efficient processing
    │
    ▼
Build scheduler (during build: events queued for next cycle)
```

### 4.3 Overflow Recovery

| Platform | Overflow Signal | Recovery Action |
|----------|----------------|----------------|
| Linux (inotify) | `IN_Q_OVERFLOW` | Full filesystem rescan + rehash |
| macOS (FSEvents) | `MustScanSubDirs` / `KernelDropped` / `UserDropped` | Full filesystem rescan |
| Windows (RDCW) | `ERROR_NOTIFY_ENUM_DIR` | Full filesystem rescan |

Full rescan performance: ~100-500ms for 100k files (walkdir + stat on SSD).

### 4.4 Debouncing

- **Normal operation**: 200ms window
- **Burst detection**: >50 events in 100ms → extend window to 1000ms
- **During build**: Queue events, process after build completes
- **Coalescing**: Identical `(path, event_kind)` within window → collapse to one

---

## 5. Execution Layer: Driver Manager

### 5.1 Driver Subprocess Lifecycle

```
1. UBL needs to execute action with mnemonic "RustCompile"
2. DriverManager checks: cached driver running for this mnemonic?
   - No → spawn `ubl-driver-rust` executable
3. Send HandshakeRequest → await HandshakeResponse
4. Send ConfigureRequest (store path, temp dir) → await ConfigureResponse
5. For each action:
   a. Stage inputs from CAS to temp dir (symlinks, zero-copy)
   b. Send Action → await ActionResult
   c. Capture outputs → compute hashes → store in CAS
6. On shutdown: send Empty → wait for exit → SIGTERM after 5s timeout
```

### 5.2 Input Staging

- Create temp directory `$UBL_STORE/tmp/<action_id>/`
- For each Input: create symlink `<tmp>/<path>` → `$UBL_STORE/cas/<hash>/<file>`
- Symlinks are zero-copy — no data movement
- After action: remove temp directory

### 5.3 Output Capture

- Driver writes outputs to paths specified in `output_names`/`output_directories`
- UBL reads each output file, computes SHA-256 hash
- Stores in CAS: `$UBL_STORE/cas/<hash>/<filename>`
- Records ActionResult in `$UBL_STORE/act/<action_hash>`

### 5.4 Persistent vs One-Shot Drivers

- Drivers declaring `CAP_PERSISTENT` → UBL sends multiple actions to same process
- Drivers declaring `CAP_MULTIPLEX` → UBL sends concurrent actions (tagged by request ID)
- Non-persistent drivers → spawn for each action (acceptable for slow-starting interpreters)

### 5.5 Sandboxing

- v1: No sandboxing (drivers are first-party code we ship and trust)
- Future: per-platform sandbox via landlock (Linux), sandbox-exec (macOS), AppContainer (Windows)

---

## 6. Remote Caching

### 6.1 Protocol

HTTP-based (simpler than gRPC REAPI; content-addressed = trustless, no signatures needed):

```
GET  /cas/<hash>        — download file by SHA-256
PUT  /cas/<hash>        — upload file (body = file bytes)
HEAD /cas/<hash>        — check if file exists
GET  /ac/<action_hash>  — check action cache (returns ActionResult JSON)
PUT  /ac/<action_hash>  — store action result
```

### 6.2 Trust Model

Content-addressed paths require NO signatures. The hash IS the verification. If you request `/cas/<hash>` and the content's SHA-256 matches `<hash>`, it's the correct content. Enables trustless remote caches — use any cache without verifying signatures (unlike Nix).

---

## 7. Build Event Protocol

UBL emits structured build events that can be consumed by the IDE (Prism) or CI systems:

```
BuildStarted { timestamp, targets }
TargetDiscovered { target, actions: [action_hashes] }
ActionCached { action_hash, duration_ms }
ActionExecuting { action_hash, mnemonic, driver }
ActionCompleted { action_hash, exit_code, duration_ms, output_hashes }
BuildCompleted { timestamp, total_duration_ms, actions_cached, actions_executed, status }
BuildFailed { timestamp, failed_actions: [(action_hash, error)] }
```

These events are streamed as newline-delimited JSON to stdout (when `--json` flag is set) or via Unix socket (when the daemon is running).

---

## 8. FFI Edge Detection

### 8.1 Detection Strategy

FFI boundaries between languages are detected via static pattern scanning of source code, using tree-sitter-based AST queries:

| Pattern | Languages | Edge Type |
|---------|-----------|-----------|
| `#[no_mangle] pub extern "C" fn` | Rust exports to C | `FFIExport` |
| `extern "C" { fn ... }` | Rust imports from C | `FFIImport` |
| `ctypes.CDLL("lib...")` / `ctypes.cdll.LoadLibrary` | Python consumes native lib | `FFIImport` |
| `cffi.FFI().dlopen("...")` | Python consumes native lib | `FFIImport` |
| `import "C"` (with preamble) | Go cgo | `FFIImport` |
| `PYBIND11_MODULE` | C++ exports to Python | `FFIExport` |
| `#[pyfunction]` / `#[pymodule]` | Rust exports to Python (PyO3) | `FFIExport` |
| `native` + `System.loadLibrary` | Java JNI | `FFIImport` |
| `NODE_API_MODULE` / `napi.h` | C++ exports to Node.js | `FFIExport` |
| `[DllImport("...")]` | C# P/Invoke | `FFIImport` |
| `DynamicLibrary.open("...")` | Dart FFI | `FFIImport` |
| `foreign import ccall` | Haskell FFI | `FFIImport` |
| `luaopen_` prefix | Lua C API | `FFIExport` |
| `Init_` prefix + `ruby.h` | Ruby C API | `FFIExport` |
| `PHP_FUNCTION` + `zend_module_entry` | PHP extension | `FFIExport` |
| `.Call("...")` / `dyn.load("...")` | R FFI | `FFIImport` |
| `ERL_NIF_INIT` | Elixir NIF | `FFIExport` |

### 8.2 Graph Integration

Detected FFI edges are injected into the action graph as special edge types. This enables:

1. **Cross-language dependency tracking**: A Python test that imports a Rust-compiled `.so` knows it depends on the Rust compilation action.
2. **Build ordering**: Rust must compile before Python type-checking of FFI calls.
3. **Prism IDE features**: Cross-language "find references", rename across language boundaries.
4. **Cycle detection**: Detect cross-language dependency cycles (e.g., Python → C → Rust → Python).

### 8.3 ABI vs API Dependencies

- **API dependencies** (source-level, e.g., `#include`, `extern block`): detectable at compile time
- **ABI dependencies** (binary-level, e.g., `ctypes.CDLL`): detectable only by symbol name resolution
- Both types are tracked in the graph but with different confidence levels:
  - API deps → `FFIExport`/`FFIImport` with high confidence
  - ABI deps → `FFIImport` with medium confidence (symbol name known, but runtime resolution may fail)

---

## Summary: What UBL Does Differently

| Feature | UBL | Bazel | Buck2 | tup | Make | Nix |
|---------|-----|-------|-------|-----|------|-----|
| Driver protocol | **Protobuf UDP** (formal, codegen) | JSON workers | JSON workers | Shell | Shell | Shell |
| Content-addressed | **Per-file CAS** | Action cache + CAS | Action cache + CAS | No | No | NAR (whole-path) |
| FS monitoring | **notify crate** (cross-platform) | inotify | Watchman | FUSE | No | No |
| Language-agnostic core | **Yes** | Partial (Java rules in core) | **Yes** | Yes | No | Yes |
| Cross-language FFI tracking | **Yes** | No | No | No | No | No |
| Cache self-verifying | **Yes** (trustless) | No (needs signature) | No (needs signature) | N/A | N/A | Experimental |
| Incrementality | Skyframe + DICE + tup | Skyframe | DICE | tup DAG | Timestamps | Content-addressed |
| IDE integration | **BGSP** (custom protocol) | BSP | BXL | None | None | None |
