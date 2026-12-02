#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
//! A window that grows and shrinks itself. On Wayland the new size takes effect without a
//! `Resized` event; the red frame should always sit on the window's edges, never be cut off.
use freya::{
    prelude::*,
    winit::dpi::LogicalSize,
};

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(400., 200.)))
}

fn app() -> impl IntoElement {
    let mut large = use_state(|| false);

    rect()
        .expanded()
        .center()
        .spacing(8.0)
        .border(
            Border::new()
                .alignment(BorderAlignment::Inner)
                .fill((220, 40, 40))
                .width(4.),
        )
        .child(if *large.read() {
            "760 × 480"
        } else {
            "400 × 200"
        })
        .child(
            Button::new()
                .on_press(move |_| {
                    let grow = !*large.peek();
                    large.set(grow);
                    let (width, height) = if grow { (760., 480.) } else { (400., 200.) };
                    Platform::get().with_window(Platform::window_id(), move |window| {
                        let _ = window.request_surface_size(LogicalSize::new(width, height).into());
                    });
                })
                .child("Toggle size"),
        )
}
