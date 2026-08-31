# gpuikit web demo (wasm)

[gpuikit](https://github.com/iamnbutler/gpuikit) components running in the
browser, compiled to WebAssembly on top of
[gpui-unofficial](https://github.com/iamnbutler/gpui-unofficial)'s web
platform (`gpui-web-gpui-unofficial`, rendered with wgpu/WebGPU).

**Live demo:** <https://iamnbutler.github.io/gpuikit-demo/>

The recipe follows gpui-unofficial's own
`crates/gpui-web-gpui-unofficial/examples/hello_web`; this demo swaps the raw
gpui elements for gpuikit components (cards, buttons, switches, sliders,
markdown, theming). gpuikit comes in as a git dependency — crates.io's gpuikit
(0.7) predates the gpui 1.x pin this needs.

## Requirements

- **Rust nightly** with `rust-src` and the `wasm32-unknown-unknown` target
  (`rust-toolchain.toml` installs these automatically on first build). Nightly
  is needed because std is rebuilt with wasm atomics (`build-std`, see
  `.cargo/config.toml`).
- **[trunk](https://trunkrs.dev)** — `cargo install trunk`
- A browser with **WebGPU** (Chrome/Edge stable, or Safari/Firefox with the
  flag enabled).

## Run locally

```bash
trunk serve
```

Then open <http://127.0.0.1:8081>.

## Deploying

`trunk build --release` produces a static `dist/`. gpui's web-worker
background executor needs `SharedArrayBuffer`, which requires cross-origin
isolation:

```
Cross-Origin-Embedder-Policy: require-corp
Cross-Origin-Opener-Policy: same-origin
```

A host that can set headers (like `trunk serve`, see `trunk.toml`) should send
those. GitHub Pages cannot, so `coi-serviceworker.js` installs a service
worker that re-serves every fetch with the headers attached (one automatic
reload on first visit). The `.github/workflows/deploy.yml` at the repo root
builds and publishes to Pages on every push to `main`.

## How it works

- `gpui_platform::application()` resolves the platform at compile time; for
  `target_family = "wasm"` that's `gpui_web::WebPlatform`, which creates the
  canvas, drives the frame loop, and dispatches background tasks onto web
  workers over shared wasm memory.
- **On the web you must use `run_embedded`, not `run`** (as of gpui 1.17.2).
  The browser owns the event loop, so `Platform::run` schedules launch and
  returns immediately; plain `Application::run` then drops the app right after
  boot — the window opens and is torn down again within the same tick (the
  symptom is a blank page whose canvas disappears and log lines like
  `background-worker-N: channel disconnected, exiting`). `run_embedded`
  returns an `ApplicationHandle` that owns the app; `std::mem::forget` it so
  the app lives for the lifetime of the tab.
- `.with_assets(gpuikit::assets())` serves gpuikit's embedded icons/fonts.
  `rust-embed` is given the `debug-embed` feature here because its default
  debug behavior reads assets from disk — which doesn't exist in the browser.
- `gpuikit::init(cx)` sets up themes, keybindings, and global state exactly as
  it does natively.

The same binary also runs natively (`cargo run`).

## Known limitations

- `gpuikit`'s text input undo grouping calls `std::time::Instant::now()`
  (`src/input/state.rs`), which panics on `wasm32-unknown-unknown` — so this
  demo avoids text fields. Porting gpuikit's `std::time` uses to the
  [`web-time`](https://crates.io/crates/web-time) crate would fix that.
- `gpuikit::fs` uses `std::fs` and won't work in the browser (nothing in this
  demo touches it).
