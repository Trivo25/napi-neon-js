Minimal example comparing wasm-bindgen, Neon, and N-API bindings that all route
into the same rayon-backed Rust helpers (structs + functions).

## Prerequisites

- Rust 1.80+
- Node 18+ (Node 20+ recommended for wasm threads)
- `wasm-pack` installed

## Install dependencies

```bash
npm --prefix js install
```

## Build artifacts

All backends:

```bash
# Neon + N-API use regular cargo builds
npm --prefix js run build:neon
npm --prefix js run build:napi

# Wasm reuses the same shared helpers but runs them sequentially
npm --prefix js run build:wasm
```

Individual targets (Neon, N-API, Wasm):

```bash
npm --prefix js run build:<backend>
```

## Run demos

```bash
npm --prefix js run demo:<backend>
# or
npm --prefix js run demo:all
```

> The wasm demo currently runs the shared helpers sequentially—no Web Worker
> setup is required.
