use vellum_update::BootstrapStage;

use super::Step;
use super::art::Art;
use super::canvas::Canvas;
use super::scene::{Button, HEIGHT, Scene, WIDTH};

struct Screen {
    art: Art,
    scale: f32,
    width: usize,
    height: usize,
}

impl Screen {
    fn new(scale: f32) -> Self {
        let (width, height) = ((WIDTH * scale) as usize, (HEIGHT * scale) as usize);
        Self {
            art: Art::new(width, height, scale),
            scale,
            width,
            height,
        }
    }

    /// Draws `scene`, and writes it to `$VELLUM_SETUP_FRAMES/<name>.png` when that is set, for a
    /// person or an agent to look at.
    fn draw(&self, scene: &Scene, name: &str) -> Vec<u32> {
        let mut pixels = vec![0; self.width * self.height];
        scene.paint(
            &mut Canvas {
                pixels: &mut pixels,
                width: self.width,
                height: self.height,
                scale: self.scale,
            },
            &self.art,
        );
        if let Some(folder) = std::env::var_os("VELLUM_SETUP_FRAMES") {
            let path = std::path::Path::new(&folder).join(format!("{name}.png"));
            let file = std::fs::File::create(path).unwrap();
            let mut encoder = png::Encoder::new(file, self.width as u32, self.height as u32);
            encoder.set_color(png::ColorType::Rgb);
            let rgb: Vec<u8> = pixels
                .iter()
                .flat_map(|pixel| pixel.to_be_bytes()[1..].to_vec())
                .collect();
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&rgb)
                .unwrap();
        }
        pixels
    }
}

fn advance(scene: &mut Scene, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as u32 {
        scene.tick(1.0 / 60.0);
    }
}

fn downloading(share: u64) -> Step {
    Step::from(BootstrapStage::Downloading {
        downloaded_bytes: share,
        total_bytes: 100,
        files_done: 0,
        files_total: 1,
    })
}

/// The number of pixels along the bar that are brighter than the empty track.
fn bar_length(screen: &Screen, pixels: &[u32]) -> usize {
    let row = (330.0 * screen.scale) as usize * screen.width;
    let columns = (120.0 * screen.scale) as usize..(520.0 * screen.scale) as usize;
    columns
        .filter(|column| pixels[row + column] >> 8 & 0xff > 0x50)
        .count()
}

#[test]
fn the_bar_follows_the_download_and_fills_when_the_game_starts() {
    let screen = Screen::new(1.0);
    let mut scene = Scene::new(true);
    advance(&mut scene, 1.0);
    assert_eq!(bar_length(&screen, &screen.draw(&scene, "connecting")), 0);
    let mut last = 0;
    for share in [25, 50, 100] {
        scene.step = downloading(share);
        advance(&mut scene, 2.0);
        let length = bar_length(&screen, &screen.draw(&scene, &format!("download-{share}")));
        let expected = 4 * share as usize * 96 / 100;
        assert!(length.abs_diff(expected) < 16, "{length} for {share}%");
        assert!(length > last);
        last = length;
    }
    // A transfer that starts again never moves the bar back.
    scene.step = downloading(10);
    advance(&mut scene, 1.0);
    let after = bar_length(&screen, &screen.draw(&scene, "restarted"));
    assert_eq!(after, last);
    assert!(!scene.full());
    scene.step = Step::Starting;
    advance(&mut scene, 1.0);
    assert!(scene.full());
    assert!(bar_length(&screen, &screen.draw(&scene, "starting")) > 390);
}

#[test]
fn the_animation_plays_the_same_at_every_frame_rate() {
    let mut slow = Scene::new(false);
    let mut fast = Scene::new(false);
    for scene in [&mut slow, &mut fast] {
        scene.step = downloading(60);
    }
    for _ in 0..30 {
        slow.tick(1.0 / 30.0);
    }
    for _ in 0..144 {
        fast.tick(1.0 / 144.0);
    }
    let screen = Screen::new(1.0);
    let (slow, fast) = (screen.draw(&slow, "30hz"), screen.draw(&fast, "144hz"));
    let far = slow
        .iter()
        .zip(&fast)
        .filter(|(a, b)| {
            (0..3).any(|c| (**a >> (8 * c) & 0xff).abs_diff(**b >> (8 * c) & 0xff) > 8)
        })
        .count();
    assert!(far < 40, "{far} pixels differ");
}

#[test]
fn a_failure_offers_retry_and_close_and_a_retry_starts_over() {
    let mut scene = Scene::new(true);
    let (retry, close, corner) = ((260.0, 340.0), (380.0, 340.0), (614.0, 26.0));
    assert_eq!(scene.hit(corner), Some(Button::Close));
    assert_eq!(scene.hit(retry), None);
    assert_eq!(scene.hit(close), None);
    scene.step = downloading(50);
    advance(&mut scene, 1.0);
    scene.error = Some("No internet connection.\nThe details.".to_owned());
    assert_eq!(scene.hit(retry), Some(Button::Retry));
    assert_eq!(scene.hit(close), Some(Button::Close));
    assert_eq!(scene.hit(corner), Some(Button::Close));
    let screen = Screen::new(1.0);
    let idle = screen.draw(&scene, "error");
    scene.hover = Some(Button::Retry);
    assert_ne!(idle, screen.draw(&scene, "error-hover"));
    scene.retry();
    assert_eq!(scene.hit(retry), None);
    assert_eq!(bar_length(&screen, &screen.draw(&scene, "retried")), 0);
}

#[test]
fn every_moment_draws_at_common_display_scales() {
    for scale in [1.0, 1.5] {
        let screen = Screen::new(scale);
        let mut scene = Scene::new(false);
        for tick in 0..4 {
            advance(&mut scene, 0.25);
            scene.step = downloading(tick * 28);
            screen.draw(&scene, &format!("deal-{scale}-{tick}"));
        }
        scene.step = Step::Starting;
        advance(&mut scene, 0.6);
        let pixels = screen.draw(&scene, &format!("end-{scale}"));
        // The V's gold is at the middle of the gathered cards.
        let middle =
            pixels[(150.0 * scale) as usize * screen.width + (WIDTH / 2.0 * scale) as usize];
        assert!(
            middle >> 16 > 0x90 && middle & 0xff < middle >> 16,
            "{middle:06x}"
        );
    }
}
