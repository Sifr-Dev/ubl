# UBL — Zero-Compromise Rules

> **This is the single most important document in the UBL project.** Every line of code, every byte, every decision must be flawless. If a trait signature doesn't match the runtime requirement, change the TRAIT. Not the implementation. Not the caller. Not the tests. The trait.

---

## The Absolute Mandate

**Every decision must outperform every equivalent system in the world. No hacks. No shortcuts. No "good enough". No "we'll fix it later". No "nobody will notice".**

---

## The Four Enforcement Layers

Every change must pass all four layers:

### Layer 1 — Static Analysis (Pre-Commit)
- `cargo clippy --all-targets -- -D warnings`: ZERO warnings
- `cargo fmt --all`: clean formatting
- `cargo check --all-targets`: clean compilation
- No dead_code/unused annotations anywhere
- No unwrap in library code
- No unreachable!() in production paths
- No todo!() or unimplemented!() in production code

### Layer 2 — Architecture Review (Design)
- Every design decision documented and justified
- Alternatives considered and rejected with reasons
- No "we'll fix it later" thinking
- If the trait/contract doesn't fit, change the trait/contract, not the implementation
- No papering over architectural mismatches with interior mutability
- Every field in every conversion function must be populated

### Layer 3 — Testing (Verification)
- All tests must pass
- Edge cases explicitly tested
- Error paths tested (not just happy paths)
- Protocol conformance tests for every driver (10 tests)
- Cross-language FFI scenarios tested where applicable

### Layer 4 — Audit (Review)
- Every `unsafe` block has `// Safety:` comment justifying every invariant
- Every public function is documented (arguments, return values, panics)
- Every public type derives Debug
- No secret/undocumented behavior
- All invariants explicitly stated
- No "_" variable names for important values

---

## Absolute Bans (Unambiguous)

The following are NEVER allowed in production code:

| Pattern | Why | Alternative |
|---------|-----|-------------|
| `#[allow(dead_code)]` | Dead code is deleted | Delete the code |
| `#[allow(unused)]` | Unused code is deleted | Delete the code |
| `#[allow(unused_imports)]` | Unused imports are deleted | Delete the import |
| `.unwrap()` in library code | Panics on any error | `?`, `.expect("msg")`, proper error handling |
| `RefCell` / `Mutex<T>` for architecture reasons | If trait signature is wrong, change it | Change the trait, don't paper over it |
| `unsafe` without `// Safety:` comment | Every invariant must be documented | Add the Safety comment |
| `unreachable!()` in production paths | All paths must be reachable | Handle the case |
| Dropped fields in conversion functions | Every field must be populated | Populate every field |
| `todo!()` or `unimplemented!()` | Ship only complete code | Implement it |
| `"_"` variable name for important values | Every binding has a purpose | Name it |
| WASM components | Nightly Rust, heavy deps, lossy serialization | Use protobuf over stdin/stdout |
| Interior mutability for architecture reasons | Hides design problems | Fix the interface |
| Swallowing errors with `unwrap_or(default)` | Failures should be propagated or logged | Handle the error properly |
| Using `eprintln!` for error reporting | Structured errors must go through the diagnostic system | Use proper error types |

---

## Before Writing Code — Pre-Flight Check

Answer ALL of these:

1. **Is this the simplest correct solution, or the simplest available one?** If you chose "available" over "correct", stop and redesign.
2. **Does this leave any dead code, dead fields, or unused parameters?** If yes, delete them. Do not mark them `#[allow(dead_code)]`.
3. **Does this assume "good enough" instead of "perfect"?** If you hear yourself think "this is fine for now" or "we can fix it later", STOP. Fix it now.
4. **Would you defend every byte of this in an audit?** If not, rewrite it.
5. **Does this error path handle the failure or swallow it?** Every error must be logged, propagated, or explicitly acknowledged.
6. **Does this design have a simpler alternative with fewer concepts?** If yes, use the simpler one.
7. **Is there a precedent for this pattern in the existing codebase?** If not, consider whether it introduces inconsistency.

---

## After Writing Code — Verification Checklist

Before presenting any change:

- [ ] `cargo clippy --all-targets -- -D warnings` passes with ZERO warnings
- [ ] `cargo fmt --all` has been run
- [ ] No `#[allow(dead_code)]`, `#[allow(unused)]`, or `unwrap()` in production code
- [ ] Every `unsafe` block has `// Safety:` comment
- [ ] Every conversion function populates EVERY field
- [ ] No interior mutability (`RefCell`, `Mutex`, `AtomicBool`) for architecture workarounds
- [ ] All tests pass
- [ ] All error paths are handled, not swallowed
- [ ] No `todo!()` or `unimplemented!()` present
- [ ] Every public function has doc comments
- [ ] Every public type derives Debug

---

## Structural Reminders

If you catch yourself thinking any of these thoughts, STOP and escalate:

- "This is fine for now"
- "We can fix it later"
- "Nobody will notice this edge case"
- "The tests don't cover this but it's probably fine"
- "I'll just add a quick workaround"
- "The trait signature is wrong but I can use a Mutex to hide it"
- "WASM is simpler even though it requires nightly Rust and 21 build pipelines"
- "Just use `_` for this binding, I don't need to name it"
- "Just unwrap, this will never fail"

---

## Protocol Conformance Tests (for every driver)

Every driver MUST pass all 10 conformance tests:

1. **Handshake**: Send HandshakeRequest → expect success = true
2. **Configure**: Send ConfigureRequest → expect success = true
3. **Simple action**: Produce known output → exit_code = 0
4. **Failing action**: Should fail → exit_code != 0
5. **Multiple actions**: 5 sequential → all correct
6. **Empty input**: No inputs → handle gracefully
7. **Large output**: >1MB stdout → complete capture
8. **Shutdown**: Send Empty → clean exit within 5s
9. **Invalid input**: Malformed data → handle gracefully
10. **Concurrent** (multiplex drivers): 3 simultaneous → independent results
