//! gpuikit running in the browser.
//!
//! The same `main()` runs natively and on `wasm32-unknown-unknown`: the only
//! web-specific line is `gpui_platform::web_init()`, which installs the panic
//! hook and console logging. `gpui_platform::application()` picks
//! `gpui_web::WebPlatform` (wgpu/WebGPU) when compiled for wasm.

use std::sync::Arc;

use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, size, App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render,
    Styled, Window, WindowBounds, WindowOptions,
};
use gpuikit::elements::{
    badge::badge,
    button::button,
    card::card,
    checkbox::{checkbox, Checkbox},
    progress::progress,
    separator::separator,
    slider::{slider, Slider},
    switch::{switch, Switch},
    typography::{h1, p, small},
};
use gpuikit::layout::{h_stack, v_stack};
use gpuikit::markdown::{Markdown, MarkdownElement};
use gpuikit::theme::{ActiveTheme, GlobalTheme, Theme, Themeable};

const SAMPLE_MARKDOWN: &str = r#"### Markdown, parsed off the main thread

The document you are reading was parsed by `gpuikit::markdown` on a
**background executor** — on the web that means a web worker sharing wasm
memory with the render loop.

- GPU-rendered UI (WebGPU via wgpu)
- Same Rust code natively and in the browser
- `gpui-unofficial` + `gpuikit`, no JavaScript beyond the loader

```rust
fn main() {
    gpui_platform::web_init();
    let app = gpui_platform::application();
    std::mem::forget(app.run_embedded(|cx| { /* … */ }));
}
```
"#;

struct Demo {
    clicks: usize,
    wifi: Entity<Switch>,
    bluetooth: Entity<Switch>,
    agree: Entity<Checkbox>,
    volume: Entity<Slider>,
    markdown: Entity<Markdown>,
    dark: bool,
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            clicks: 0,
            wifi: cx.new(|_cx| switch("wifi-switch", true).label("Wi-Fi")),
            bluetooth: cx.new(|_cx| switch("bt-switch", false).label("Bluetooth")),
            agree: cx.new(|_cx| checkbox("agree", false).label("Ship it to the web")),
            volume: cx.new(|_cx| {
                slider("volume", 0.6, 0.0..=1.0)
                    .label("Volume")
                    .step(0.05)
            }),
            markdown: cx.new(|cx| Markdown::new(SAMPLE_MARKDOWN, cx)),
            dark: true,
        }
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let clicks = self.clicks;
        let dark = self.dark;

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(theme.bg())
            .text_color(theme.fg())
            .overflow_hidden()
            .p_8()
            .child(
                v_stack()
                    .w(px(560.))
                    .gap_5()
                    // Header
                    .child(
                        v_stack()
                            .gap_1()
                            .child(h1("gpuikit on the web"))
                            .child(small(
                                "GPUI (gpui-unofficial) compiled to WebAssembly, \
                                 rendering with WebGPU. Everything below is a gpuikit \
                                 component.",
                            )),
                    )
                    // Theme + counter row
                    .child(
                        h_stack()
                            .gap_3()
                            .items_center()
                            .child(
                                button(
                                    "theme-toggle",
                                    if dark { "Switch to light theme" } else { "Switch to dark theme" },
                                )
                                .on_click(cx.listener(|this, _event, window, cx| {
                                    this.dark = !this.dark;
                                    let theme = if this.dark {
                                        Theme::gruvbox_dark()
                                    } else {
                                        Theme::gruvbox_light()
                                    };
                                    cx.set_global(GlobalTheme(Arc::new(theme)));
                                    window.refresh();
                                    cx.notify();
                                })),
                            )
                            .child(
                                button("count", "Click me").on_click(cx.listener(
                                    |this, _event, _window, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    },
                                )),
                            )
                            .when(clicks > 0, |this| {
                                this.child(badge(format!(
                                    "{clicks} click{}",
                                    if clicks == 1 { "" } else { "s" }
                                )))
                            }),
                    )
                    // Controls card
                    .child(
                        card()
                            .title("Controls")
                            .description("Stateful components, driven by gpui entities")
                            .body(
                                v_stack()
                                    .gap_4()
                                    .child(
                                        h_stack()
                                            .gap_6()
                                            .child(self.wifi.clone())
                                            .child(self.bluetooth.clone()),
                                    )
                                    .child(self.agree.clone())
                                    .child(separator())
                                    .child(self.volume.clone())
                                    .child(
                                        v_stack()
                                            .gap_1()
                                            .child(small("Progress"))
                                            .child(progress(0.7)),
                                    ),
                            ),
                    )
                    // Markdown card
                    .child(
                        card()
                            .title("Markdown")
                            .body(MarkdownElement::new(self.markdown.clone())),
                    )
                    .child(
                        div().text_color(theme.fg_muted()).child(p(
                            "Served by trunk with COOP/COEP headers so wasm threads \
                             (SharedArrayBuffer) and WebGPU are available.",
                        )),
                    ),
            )
    }
}

fn boot(cx: &mut App) {
    gpuikit::init(cx);

    let bounds = Bounds::centered(None, size(px(720.), px(760.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_window, cx| cx.new(Demo::new),
    )
    .expect("failed to open window");
    cx.activate(true);
}

fn main() {
    let app = gpui_platform::application().with_assets(gpuikit::assets());

    // On the web `Platform::run` schedules launch and returns immediately —
    // the browser owns the event loop. Plain `Application::run` would then
    // drop the app right after boot (tearing down the window and workers), so
    // use `run_embedded` and leak the handle: the page owns the app for the
    // lifetime of the tab.
    #[cfg(target_family = "wasm")]
    {
        gpui_platform::web_init();
        std::mem::forget(app.run_embedded(boot));
    }

    #[cfg(not(target_family = "wasm"))]
    app.run(boot);
}
