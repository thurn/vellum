//! The words and sizes the Settings card shows for its graphics, accessibility and audio
//! settings.

use super::super::Inputs;
use crate::settings::{FpsLimit, Graphics, ReduceMotion, RenderScale, WindowSize};
use game_table::words::Words;
use vellum_messages::{Arg, Msg};

/// The size in pixels that a render scale draws in full screen, from the display's size (the
/// window fills the display then) in physical pixels.
pub(super) fn render_size_label(input: &Inputs, scale: RenderScale) -> Msg {
    let window = input.window;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a display's size in pixels is a small positive number"
    )]
    let pixels = |points: f32| {
        let display = (points * window.scale).round() as u32;
        (display * scale.percent() + 50) / 100
    };
    let (width, height) = (pixels(window.size.width), pixels(window.size.height));
    Msg::screen_window_size(Arg::Text(width.to_string()), Arg::Text(height.to_string()))
}

/// A share written as `100%`. The number is passed as text so that it is not given a
/// thousands separator.
pub(super) fn percent(words: &Words, percent: u32) -> String {
    words.format(&Msg::screen_percent(Arg::Text(percent.to_string())))
}

pub(super) fn limit_label(limit: FpsLimit) -> Msg {
    match limit {
        FpsLimit::Display => Msg::screen_fps_display(),
        FpsLimit::Sixty => Msg::screen_fps_sixty(),
        FpsLimit::Thirty => Msg::screen_fps_thirty(),
    }
}

pub(super) fn motion_label(motion: ReduceMotion) -> Msg {
    match motion {
        ReduceMotion::System => Msg::screen_motion_system(),
        ReduceMotion::On => Msg::screen_on(),
        ReduceMotion::Off => Msg::screen_off(),
    }
}

pub(super) fn quality_label(graphics: Graphics) -> Msg {
    match graphics {
        Graphics::Automatic => Msg::screen_quality_automatic(),
        Graphics::Baseline => Msg::screen_quality_baseline(),
        Graphics::Enhanced => Msg::screen_quality_enhanced(),
    }
}

pub(super) fn window_sizes(input: &Inputs) -> Vec<WindowSize> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window's size in points is a small positive number"
    )]
    let now = {
        let size = input.window.size;
        WindowSize::of(size.width.round() as u32, size.height.round() as u32)
    };
    let settings = input.settings;
    let mut sizes = WindowSize::PRESETS.to_vec();
    for extra in [settings.window_size, now] {
        if !sizes.contains(&extra) {
            sizes.push(extra);
        }
    }
    sizes
}

pub(super) fn size_label(size: WindowSize) -> Msg {
    let (width, height) = size.size();
    Msg::screen_window_size(Arg::Text(width.to_string()), Arg::Text(height.to_string()))
}
