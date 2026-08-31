---
name: no-compromises
description: Use on EVERY task. The zero-compromise mandate for UBL. Every line of code must be flawless, no hacks, no shortcuts, no dead code, no interior mutability, no swallowed errors.
---

# No Compromises — UBL Zero-Compromise Mandate

This is the single most important rule in the UBL project. **Every decision must outperform every equivalent system in the world. No hacks. No shortcuts. No "good enough".**

## The Rule

**Every line, every byte, every decision must be flawless.** If a trait signature doesn't match the runtime requirement, change the TRAIT. Not the implementation. Not the caller. Not the tests. The trait.

## Before Writing Code — Pre-Flight Check

Answer ALL of these:

1. **Is this the simplest correct solution, or the simplest available one?** If you chose "available" over "correct", stop and redesign.
2. **Does this leave any dead code, dead fields, or unused parameters?** If yes, delete them. Do not mark them `#[allow(dead_code)]`.
3. **Does this assume "good enough" instead of "perfect"?** If you hear yourself think "this is fine for now" or "we can fix it later", STOP. Fix it now.
4. **Would you defend every byte of this in an audit?** If not, rewrite it.
5. **Does this error path handle the failure or swallow it?** Every error must be logged, propagated, or explicitly acknowledged.

## Absolute Bans (Unambiguous)

The following are NEVER allowed in production code:

| Pattern | Why | Alternative |
|---------|-----|-------------|
| `#[allow(dead_code)]` | Dead code is deleted | Delete the code |
| `#[allow(unused)]` | Unused code is deleted | Delete the code |
| `.unwrap()` in library code | Panics on any error | `?`, `.expect("msg")`, proper error handling |
| `RefCell` / `Mutex<T>` for architecture reasons | If the trait signature is wrong, change it | Change the trait, don't paper over it |
| `unsafe` without `// Safety:` comment | Every invariant must be documented | Add the Safety comment |
| `unreachable!()` in production paths | All paths must be reachable | Handle the case |
| Dropped fields in conversion functions | Every field must be populated | Populate every field |
| `todo!()` or `unimplemented!()` | Ship only complete code | Implement it |
| `"_"` variable name for important values | Every binding has a purpose | Name it |
| WASM components | Nightly Rust, heavy deps, lossy serialization | Use protobuf over stdin/stdout |
| Swallowing errors with `unwrap_or(default)` | Failures should be propagated or logged | Handle the error properly |

## After Writing Code — Verification Checklist

Before presenting any change, run these checks:

- [ ] `cargo clippy --all-targets -- -D warnings` passes with ZERO warnings
- [ ] `cargo fmt --all` has been run
- [ ] No `#[allow(dead_code)]`, `#[allow(unused)]`, or `unwrap()` in production code
- [ ] Every `unsafe` block has `// Safety:` comment
- [ ] Every conversion function populates EVERY field
- [ ] No interior mutability (`RefCell`, `Mutex`, `AtomicBool`) for architecture workarounds
- [ ] All tests pass
- [ ] All error paths are handled, not swallowed

## Structural Reminder

If you catch yourself thinking any of these thoughts, STOP and escalate to the user:

- "This is fine for now"
- "We can fix it later"
- "Nobody will notice this edge case"
- "The tests don't cover this but it's probably fine"
- "I'll just add a quick workaround"
