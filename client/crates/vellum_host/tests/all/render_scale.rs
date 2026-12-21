//! The render scale setting changes the desktop picture's rasterization, even on a Retina
//! display, while the same table still responds to the same pointer coordinates.

use app_client::settings::{Graphics, RenderScale, Setting, Settings};
use app_client::{Client, Config, Input};
use app_screens::screens::settings::Message;
use glam::Vec2;
use kit_base::atlas::Tier;
use kit_frame::frame::{Frame, Role};
use kit_probe::agent::{TreeOptions, tree};
use kit_ui::element::Action;
use kit_ui::input::{Input as DeviceInput, Insets, Size};
use vellum_host::{Chosen, Draw, FrameLoop, Shown, Ticks};
use vellum_protocol::testing::ViewBuilder;
use vellum_render::{Limits, Renderer, Target};

struct Display;

impl Ticks for Display {
    fn set_running(&mut self, _: bool) {}
}

#[derive(Default)]
struct FrameProbe(Option<Frame>);

impl Draw for FrameProbe {
    fn draw(&mut self, frame: &Frame) -> Option<Shown> {
        self.0 = Some(frame.clone());
        Some(Shown::default())
    }
}

#[test]
fn full_screen_render_scale_keeps_the_element_tree_and_press_targets() {
    let data = crate::test_data::data();
    let mut client = Client::new(data.clone(), Config::LARGEST);
    client.handle(Input::Settings(Settings {
        render_scale: RenderScale::Half,
        ..Settings::default()
    }));
    let mut host = FrameLoop::new(client, Display);
    assert_eq!(host.render_scale(true), 50);
    assert_eq!(host.render_scale(false), 100);
    let mut renderer = Renderer::headless(Limits::Downlevel, data.lighting).expect("a GPU device");
    let [width, height] = [1600, 1000];
    let mut target = Target::offscreen(&renderer, width, height);
    host.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 800.0,
            height: 500.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    host.handle(Input::Update(Box::new(ViewBuilder::sample().update())));
    let mut probe = FrameProbe::default();
    host.tick(1, &mut probe).expect("the table is drawn");
    let half = probe.0.take().expect("the frame");
    renderer.set_render_scale(host.render_scale(true));
    let scaled = renderer.render(&half, &mut target);
    let half_pixels = renderer.try_read(&target).expect("the scaled picture");

    host.client()
        .dispatch(&Action::new(Message::Change(Setting::RenderScale(
            RenderScale::Full,
        ))));
    while host.next_request().is_some() {}
    assert_eq!(host.render_scale(true), 100);
    host.tick(1, &mut probe)
        .expect("changing the setting redraws");
    let full = probe.0.take().expect("the frame");
    renderer.set_render_scale(host.render_scale(true));
    let direct = renderer.render(&full, &mut target);
    let full_pixels = renderer.try_read(&target).expect("the full-size picture");

    let options = TreeOptions {
        full: true,
        ..TreeOptions::default()
    };
    assert_eq!(
        tree(&half, &options).unwrap(),
        tree(&full, &options).unwrap()
    );
    let press = |frame: &Frame, point| frame.pick(point, |element| element.interactive);
    let mut cards_hit = 0;
    for element in &full.resolved {
        let point = element.corners.iter().sum::<Vec2>() / 4.0;
        let hit = press(&full, point);
        assert_eq!(press(&half, point), hit, "press at {point:?}");
        if hit.is_some_and(|index| full.resolved[index as usize].role == Role::Card) {
            cards_hit += 1;
        }
    }
    assert!(cards_hit > 0, "the fixture has cards that take a press");
    assert_eq!(scaled.draw_calls, direct.draw_calls + 1);
    assert_eq!(half_pixels.len(), (width * height * 4) as usize);
    assert_ne!(
        half_pixels, full_pixels,
        "the rendered image uses the lower resolution"
    );
    assert!(
        half_pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[..3] != [0, 0, 0])
    );
}

#[test]
fn mobile_enhanced_uses_profile_render_scale_without_fullscreen() {
    let data = crate::test_data::data();
    let expected = data.lighting.effective(true).enhanced.render_scale;
    assert_eq!(expected, 85);

    // Standard (non-mobile) Enhanced stays at 100% when windowed.
    let standard_client = Client::new(data.clone(), Config::LARGEST);
    let standard = FrameLoop::new(standard_client, Display)
        .paced(60.0, Chosen::new(Graphics::Enhanced, true, Tier::Baseline));
    assert_eq!(standard.render_scale(false), 100);

    // Mobile Baseline stays at 100% even with the mobile profile enabled.
    let baseline_client = Client::new(data.clone(), Config::LARGEST);
    let mobile_baseline = FrameLoop::new(baseline_client, Display)
        .with_mobile_profile(true)
        .paced(60.0, Chosen::new(Graphics::Baseline, true, Tier::Baseline));
    assert_eq!(mobile_baseline.render_scale(false), 100);

    // Mobile Enhanced applies the profile's default 85% scale even with fullscreen = false.
    let mobile_client = Client::new(data.clone(), Config::LARGEST);
    let mut mobile = FrameLoop::new(mobile_client, Display)
        .with_mobile_profile(true)
        .paced(60.0, Chosen::new(Graphics::Enhanced, true, Tier::Baseline));
    assert_eq!(mobile.render_scale(false), expected);

    let mut renderer =
        Renderer::headless_for_profile(Limits::Default, data.lighting, true).expect("a GPU device");
    assert!(renderer.enhanced_available());
    let [width, height] = [1600, 1000];
    let mut target = Target::offscreen(&renderer, width, height);
    mobile.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 800.0,
            height: 500.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    mobile.handle(Input::Update(Box::new(ViewBuilder::sample().update())));
    let mut probe = FrameProbe::default();
    mobile.tick(1, &mut probe).expect("the table is drawn");
    let frame = probe.0.take().expect("the frame");
    assert_eq!(frame.tier, Tier::Enhanced);

    renderer.set_render_scale(mobile.render_scale(false));
    assert_eq!(renderer.raster_size([width, height]), [1360, 850]);
    let drawn = renderer.render(&frame, &mut target);
    assert!(drawn.draw_calls > 0);
    let pixels = renderer.try_read(&target).expect("the mobile picture");
    assert_eq!(pixels.len(), (width * height * 4) as usize);
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[..3] != [0, 0, 0])
    );
}
