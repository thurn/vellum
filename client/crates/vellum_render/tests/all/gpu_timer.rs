//! Check the GPU timer's worker lifetime and the measurements it returns for each frame.

use std::time::Instant;

use vellum_render::{Limits, Renderer};

// The thread registry identifies both tests' workers by the same name.
static TIMER: std::sync::Mutex<()> = std::sync::Mutex::new(());

const NAME: &str = "scene GPU timing";

#[test]
fn the_timer_thread_is_joined_when_the_timer_drops() {
    let _guard = TIMER.lock().unwrap();
    let renderer =
        Renderer::headless(Limits::Default, crate::lighting()).expect("a GPU adapter and device");
    let timer = renderer.gpu_timer(Instant::now(), || {});
    assert!(vellum_threads::registry::running().contains(&NAME.to_owned()));
    drop(timer);
    assert!(!vellum_threads::registry::running().contains(&NAME.to_owned()));
    drop(renderer);
}

/// A private Metal layer exercises the window device and its asynchronous query readback.
/// Waiting for each completion lets the next sample reuse the same query buffer.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
#[allow(unsafe_code)]
fn metal_samples_only_the_passes_drawn_in_this_frame() {
    use std::ptr::NonNull;
    use std::time::Duration;

    use objc2::rc::Retained;
    use objc2_quartz_core::CAMetalLayer;
    use vellum_render::GpuPass::{Bloom, FlatLayer, Main, Menu, PanelBlur, Shadow};
    use vellum_render::{GpuPass, Native, Presented};

    let _guard = TIMER.lock().unwrap();
    let layer = CAMetalLayer::new();
    let native =
        Native::MetalLayer(NonNull::new(Retained::as_ptr(&layer).cast_mut().cast()).unwrap());
    // SAFETY: the layer stays alive until after the surface and its renderer drop.
    let (mut renderer, mut surface) =
        unsafe { Renderer::for_native(native, 200, 200, crate::lighting(), true) }.unwrap();
    assert!(renderer.samples_gpu_time());
    let timer = renderer.gpu_timer(Instant::now(), || {});

    let [effects, menu, plain] = enhanced_frames();
    let mut tick = 0;
    for (frame, warm, passes) in [
        (
            &effects,
            false,
            &[Shadow, Main, Bloom, PanelBlur, FlatLayer][..],
        ),
        (&menu, false, &[Shadow, Main, FlatLayer, Menu][..]),
        // Warm once so the static shadow map is cached regardless of the query stride; the
        // sampled frame then skips the shadow pass and must not report a stale Shadow time.
        (&plain, true, &[Main][..]),
    ] {
        if warm {
            let _ = renderer.present(frame, &mut surface, || {});
        }
        loop {
            tick += 1;
            let shown = renderer.present_timed(frame, &mut surface, || {}, Some((&timer, tick)));
            assert!(
                matches!(
                    shown,
                    Presented::Shown {
                        gpu_in_flight: Some(_),
                        ..
                    }
                ),
                "{shown:?}"
            );
            let mut sample = None;
            let start = Instant::now();
            let gpu = loop {
                timer.drain(|completion| sample = Some(completion));
                if let Some(gpu) = sample {
                    break gpu;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(30),
                    "no GPU completion"
                );
                std::thread::sleep(Duration::from_millis(1));
            };
            assert_eq!(gpu.tick, tick);
            assert_eq!(gpu.main_pass_gpu_ns, gpu.pass_gpu_ns[Main as usize]);
            if !gpu.main_pass_sampled {
                assert_eq!(gpu.pass_gpu_ns, [None; GpuPass::COUNT]);
                assert_eq!(gpu.total_gpu_ns, None);
                assert!(tick < 100, "no sampled frame");
                continue;
            }
            let mut expected = [false; GpuPass::COUNT];
            for &pass in passes {
                expected[pass as usize] = true;
            }
            assert_eq!(
                gpu.pass_gpu_ns.map(|time| time.is_some()),
                expected,
                "{gpu:?}"
            );
            assert_eq!(
                gpu.total_gpu_ns,
                Some(gpu.pass_gpu_ns.iter().flatten().sum())
            );
            break;
        }
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn enhanced_frames() -> [kit_frame::frame::Frame; 3] {
    use glam::{Affine3A, Vec2, Vec3};
    use kit_base::atlas::Tier;
    use kit_base::geometry::Rect;
    use kit_base::paint::Filter;
    use kit_frame::frame::{BackdropPanel, Band, Draw, Frame, FrameBuilder, sprites};

    let size = Vec2::splat(100.0);
    let transform = Affine3A::from_scale(size.extend(1.0));
    let panel = Draw::panel(transform, [255; 4], [0; 4], size, 0.0, 0.0);
    let menu = super::text::menu_row(panel, 1.0, false, Tier::Enhanced);
    let mut effects = Frame::with_capacity(0, 5, 0);
    let mut builder = FrameBuilder::new(&mut effects, Tier::Enhanced, crate::card());
    builder.camera(super::render::overhead());
    builder.draw(Band::Opaque, super::render::card(Vec3::ZERO, 0, [255; 4]));
    builder.draw(
        Band::Glows,
        Draw::glow(transform, [255; 4], sprites::DISC, 0.0),
    );
    let rect = Rect {
        x: 50.0,
        y: 50.0,
        width: 100.0,
        height: 100.0,
    };
    builder.draw(Band::Layer, panel);
    builder.backdrop_panel(
        &[Filter::Blur(3.0)],
        1.0,
        BackdropPanel {
            rect,
            clip: rect,
            radius: 2.0,
            opacity: 1.0,
        },
    );
    builder.draw(Band::Layer, panel);
    builder.draw(Band::Layer, panel);
    builder.finish();

    let mut plain = Frame::with_capacity(0, 1, 0);
    let mut builder = FrameBuilder::new(&mut plain, Tier::Enhanced, crate::card());
    builder.camera(super::render::overhead());
    builder.draw(Band::Opaque, super::render::card(Vec3::ZERO, 0, [255; 4]));
    builder.finish();

    [effects, menu, plain]
}
