# gpuikit-demo

Demos for [gpuikit](https://github.com/iamnbutler/gpuikit), a UI toolkit for
[GPUI](https://github.com/iamnbutler/gpui-unofficial) applications.

## Demos

| Demo | What it shows | Live |
| --- | --- | --- |
| [`demos/web`](demos/web) | gpuikit compiled to WebAssembly, rendering with WebGPU in the browser | <https://iamnbutler.github.io/gpuikit-demo/> |

The web demo is built and deployed to GitHub Pages by
[`.github/workflows/deploy.yml`](.github/workflows/deploy.yml) on every push
to `main`. It needs a WebGPU-capable browser (Chrome/Edge stable; Safari and
Firefox behind a flag).

## License

MIT OR Apache-2.0, matching gpuikit.
