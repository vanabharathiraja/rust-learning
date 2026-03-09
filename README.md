# Rust Learning — WASM Rendering Engine + NLP Lab

A foundation workspace for learning Rust while building real things:
a **WebAssembly rendering engine** and **lightweight NLP/LLM primitives**.

```
rust-learning/
├── Cargo.toml              ← workspace root
├── .cargo/config.toml      ← Cargo + WASM flags
├── build.ps1 / build.sh    ← one-command WASM build
├── web/
│   └── index.html          ← browser demo harness
└── crates/
    ├── basics/             ← Rust fundamentals (run these first)
    ├── wasm-renderer/      ← Canvas 2D + WebGL engine → WASM
    └── nlp-lab/            ← Tokenizer, spell-check, TF-IDF, BoW → WASM
```

---

## Prerequisites

| Tool | Purpose | Install |
|------|---------|---------|
| [Rust](https://rustup.rs) | compiler | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| `wasm32` target | WASM compile target | `rustup target add wasm32-unknown-unknown` |
| [wasm-pack](https://rustwasm.github.io/wasm-pack/) | WASM build + JS glue | `cargo install wasm-pack` |
| Python 3 _(optional)_ | dev server | system python |

---

## Quick Start

### 1 — Learn Rust basics

Each concept has a self-contained runnable example:

```powershell
cargo run -p basics                          # overview menu
cargo run -p basics --example ownership      # ownership & borrowing
cargo run -p basics --example traits         # traits & generics
cargo run -p basics --example iterators      # iterators & adapters
cargo run -p basics --example error_handling # Result, Option, ?
cargo run -p basics --example concurrency    # threads, channels, Arc<Mutex>
cargo run -p basics --example closures       # Fn / FnMut / FnOnce
```

### 2 — Build the WASM modules

```powershell
# Windows
.\build.ps1

# macOS / Linux / WSL
chmod +x build.sh && ./build.sh
```

This produces two `pkg/` directories:
- `crates/wasm-renderer/pkg/`
- `crates/nlp-lab/pkg/`

### 3 — Open the demo

```powershell
# serve from repo root (browser needs a real server for ES modules)
.\build.ps1 -Serve
# then open http://localhost:8080/web/index.html
```

---

## Crate Guide

### `crates/basics`

Pure native Rust — no WASM, no JS. Examples covering:

| Example | Concepts |
|---------|----------|
| `ownership` | moves, borrows, lifetimes, clone vs copy |
| `traits` | trait impl, generics, dynamic dispatch, operator overload |
| `iterators` | adapters, lazy eval, custom `Iterator`, fold, zip |
| `error_handling` | `Result`, `Option`, `?`, custom error types, `From` |
| `concurrency` | `spawn`, `mpsc`, `Arc<Mutex<T>>`, scoped threads |
| `closures` | capture modes, `Fn`/`FnMut`/`FnOnce`, higher-order fns |

### `crates/wasm-renderer`

Compiles to WASM. Exposes to JavaScript:

| API | Description |
|-----|-------------|
| `Canvas2D` | 2-D drawing — rect, circle, line, text |
| `Canvas2D.demo_scene()` | render a demo grid + circles |
| `WebGlRenderer` | WebGL 1.0 — compiles GLSL, uploads VBO, draws |
| `WebGlRenderer.render()` | draw the coloured triangle |
| `demo_scene_json()` | returns a scene-graph tree as JSON |

Internal (Rust-only): `SceneNode` tree with depth-first walk.

### `crates/nlp-lab`

Compiles to WASM. Exposes to JavaScript:

| API | Description |
|-----|-------------|
| `tokenize(text)` | whitespace + punctuation tokenizer |
| `remove_stopwords(tokens)` | filter common English stop-words |
| `SpellChecker` | zspell dictionary lookup & sentence check |
| `TfIdf` | add docs, score queries (TF × IDF) |
| `BowEmbedder` | bag-of-words vectors + cosine similarity |
| `NlpPipeline` | composable steps: `tokenize`, `lowercase`, `stopwords` |

---

## Roadmap / Experiments

- [ ] **Rendering** — transform matrices (translate / rotate / scale), sprite batching
- [ ] **WebGL** — texture loading, camera, simple 3-D mesh
- [ ] **NLP** — BPE tokenizer, n-gram language model, perplexity scoring
- [ ] **LLM** — integrate [candle](https://github.com/huggingface/candle) (HuggingFace Rust) for tiny model inference in WASM
- [ ] **Spell** — wire real Hunspell `.aff`/`.dic` files (en_US, ar)
- [ ] **Perf** — `wasm-opt`, SIMD experiments, SharedArrayBuffer

---

## Useful Commands

```powershell
# Check everything compiles (native)
cargo check --workspace

# Run all tests (native)
cargo test --workspace

# Check WASM compilation without linking
cargo check -p wasm-renderer --target wasm32-unknown-unknown
cargo check -p nlp-lab       --target wasm32-unknown-unknown

# Build only one crate
.\build.ps1 -Crate renderer
.\build.ps1 -Crate nlp

# Release (optimised, smaller .wasm)
.\build.ps1 -Release

# Inspect generated WASM
wasm-pack build crates/nlp-lab --target web --dev
ls crates/nlp-lab/pkg/
```

---

## Learning Resources

- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust and WebAssembly](https://rustwasm.github.io/docs/book/)
- [wasm-bindgen Guide](https://rustwasm.github.io/docs/wasm-bindgen/)
- [web-sys API docs](https://rustwasm.github.io/wasm-bindgen/api/web_sys/)
- [zspell crate](https://docs.rs/zspell)
- [candle (HuggingFace Rust ML)](https://github.com/huggingface/candle)
