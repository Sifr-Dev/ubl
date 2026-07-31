# Contributing to UBL

## Code of Conduct

This project is committed to providing a welcoming, inclusive, and harassment-free experience for everyone.

## Getting Started

1. Read `AGENTS.md` and `ARCHITECTURE.md` to understand the project
2. Read `RULES.md` — the zero-compromise mandate applies to every contribution
3. Read `ROADMAP.md` to see what phase we're in
4. Check the issue tracker for open tasks

## Development Setup

```bash
# Clone the repo
git clone https://github.com/your-org/ubl
cd ubl

# Build
cargo build

# Run tests
cargo test

# Lint (must pass before any commit)
cargo clippy --all-targets -- -D warnings

# Format
cargo fmt --all
```

## Pull Request Process

1. Every PR must pass CI: clippy, fmt, test
2. Every PR must include tests for new functionality
3. Every PR must include documentation for public APIs
4. No `#[allow(dead_code)]`, `unwrap()` in library code, `unsafe` without `// Safety:`, or `todo!()` in production code
5. Architectural changes must be discussed in an issue first

## Driver Development

To add a new language driver:

1. Create `ubl-driver-<language>/` directory
2. Implement the UDP protocol (see `proto/ubl-driver.proto`)
3. Pass all 10 protocol conformance tests (see `RULES.md`)
4. Add CI job for the new driver

## Coding Conventions

- All public types derive `Debug`
- All public functions have doc comments
- No interior mutability for architecture reasons
- Error paths are never swallowed
- Every field in conversion functions is populated
