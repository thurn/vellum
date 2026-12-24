//! Choosing the tier at startup (docs/vellum-3d.md, "Choosing a tier"). Once the renderer is ready,
//! with the setting at Automatic, the app draws the `stress-255` board in the Enhanced tier
//! into an offscreen target of the window's size once unmeasured and then
//! for the count in `tier-probe.json`, waiting for the GPU after each. It chooses Enhanced
//! when the median of them took less than `share` of the display's refresh interval. The
//! median, not the slowest: each frame is timed on the wall clock, so on a loaded machine one
//! slow frame says more about the load than about the GPU. A wrong choice of Enhanced
//! corrects itself, because the rate rule drops the tier when frames stay late. The setting at
//! Baseline or Enhanced fixes the tier instead, and measures nothing.
//!
//! On Linux and Windows the native host shows the first frame with Baseline while the Enhanced
//! pipelines compile. It runs this measurement as soon as they are ready.
//!
//! On this Mac (an Apple M5 Max at 1600 by 900 points, scale 1, while the machine ran other
//! sessions' checks) choosing the tier took about 50 ms, which is the time the measurement
//! adds before the first frame.

use kit_ui::input::Input as DeviceInput;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::settings::{Graphics, Settings};
use app_client::{Client, Config};
use kit_base::data::Data;
use kit_ui::input::{Insets, Size, Tier};
use serde::{Deserialize, Serialize};
use vellum_host::{Chosen, Opening};
use vellum_protocol::protocol::SessionId;
use vellum_protocol::{GameUpdate, performance_probe};
use vellum_render::{Renderer, Target};

/// How many permanents the measured board holds: the `stress-255` gate's board.
const PERMANENTS: u16 = 255;

/// Wall-clock budget for the measured frames of the startup probe. Once the measured draws reach
/// this budget, the probe stops early and decides from the frames drawn so far, so a slow GPU or
/// software renderer never stalls surface attachment into the hang watchdog.
const PROBE_BUDGET: Duration = Duration::from_secs(1);

/// What the measurement found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Probe {
    /// The number of measured frames configured for the probe.
    pub frames: usize,
    /// The slowest of the frames drawn, or `None` when none was, because the renderer has no
    /// Enhanced tier.
    pub slowest: Option<Duration>,
    /// The median of the frames drawn, which decides, or `None` when none was.
    pub median: Option<Duration>,
    /// The display's refresh interval.
    pub interval: Duration,
    /// The tier the measurement chose.
    pub chosen: Tier,
}

/// Overrides the measurement's verdict (`--probe pass|fail`, tools builds only), so that a test
/// of the tier choice does not depend on how loaded the machine is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

/// The frame log's `tier` line: how the tier was chosen at startup.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tiered {
    /// The setting: `automatic`, `baseline` or `enhanced`.
    pub setting: String,
    /// The slowest measured frame, in milliseconds, when frames were measured.
    pub slowest_ms: Option<f64>,
    /// The median measured frame, in milliseconds, when frames were measured. The tier is
    /// chosen by this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_ms: Option<f64>,
    /// How long choosing the tier took, in milliseconds.
    #[serde(default)]
    pub took_ms: f64,
    /// The configured frame count when the setting is Automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_frames: Option<usize>,
    /// The display's refresh interval, in milliseconds.
    pub interval_ms: f64,
    /// The tier the client starts in: `baseline` or `enhanced`.
    pub tier: String,
}

/// Measures how fast `renderer` draws the Enhanced tier in a window of `size` logical points at
/// `scale`, on a display of `display_hz`. Draws nothing when the renderer has no Enhanced tier.
#[must_use]
pub fn probe(
    renderer: &mut Renderer,
    size: Size,
    scale: f32,
    display_hz: f32,
    data: Arc<Data>,
) -> Probe {
    let interval = Duration::from_secs_f64(1.0 / f64::from(display_hz.max(1.0)));
    let tuning = data.tier_probe;
    // A phone waits for fewer GPU round trips at startup. Measure the same scaled scene
    // and full-resolution flat layer that the host draws during play.
    let frames = if renderer.mobile_profile() {
        tuning
            .mobile_frames
            .map_or(tuning.frames, std::num::NonZeroUsize::get)
    } else {
        tuning.frames
    };
    if !renderer.enhanced_available() {
        return Probe {
            frames,
            slowest: None,
            median: None,
            interval,
            chosen: Tier::Baseline,
        };
    }
    if renderer.mobile_profile() {
        renderer.set_render_scale(data.lighting.effective(true).enhanced.render_scale);
    }
    let mut client = Client::new(data, Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size,
        scale,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Update(Box::new(GameUpdate {
        session: SessionId(1),
        view: performance_probe(PERMANENTS),
    })));
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    client.prepare(0);
    let frame = client.frame(0);
    let width = (size.width * scale).round().max(1.0) as u32;
    let height = (size.height * scale).round().max(1.0) as u32;
    let mut target = Target::offscreen(renderer, width, height);
    // One frame first, not measured: the first draw into a target makes its multisampled color
    // and depth buffers and first uses each pipeline, which took ten times an ordinary frame.
    renderer.render(frame, &mut target);
    renderer.finish();
    let result = sample(frames, interval, tuning.share, PROBE_BUDGET, || {
        let started = Instant::now();
        renderer.render(frame, &mut target);
        renderer.finish();
        started.elapsed()
    });
    // The board's 255 permanents pushed the clockwork's racks out. The client draws its start
    // screen with this renderer next, and its first frames must not show the racks easing back.
    renderer.settle_table();
    result
}

/// Measures up to `frames` draws through `measure`, stopping early once `Tier::Baseline` is
/// already decided (at least `frames - frames / 2` frames missed the bar) or the measured draws
/// have spent `budget`, while always measuring at least one frame when `frames > 0`.
fn sample(
    frames: usize,
    interval: Duration,
    share: f32,
    budget: Duration,
    mut measure: impl FnMut() -> Duration,
) -> Probe {
    let limit = f64::from(share) * interval.as_secs_f64();
    let fail_at = frames - frames / 2;
    let mut times = Vec::with_capacity(frames);
    let mut elapsed = Duration::ZERO;
    let mut slow = 0;
    for _ in 0..frames {
        let frame = measure();
        elapsed += frame;
        if frame.as_secs_f64() >= limit {
            slow += 1;
        }
        times.push(frame);
        if slow >= fail_at || elapsed >= budget {
            break;
        }
    }
    Probe {
        frames,
        ..judge(&times, interval, share)
    }
}

/// The verdict on measured frame `times` at a refresh `interval`: Enhanced when their median
/// took less than `share` of the interval. With an even count the median is the slower of the
/// two middle frames. No frames choose Baseline.
#[must_use]
pub fn judge(times: &[Duration], interval: Duration, share: f32) -> Probe {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    let median = sorted.get(sorted.len() / 2).copied();
    let slowest = sorted.last().copied();
    let chosen = match median {
        Some(median) if median.as_secs_f64() < f64::from(share) * interval.as_secs_f64() => {
            Tier::Enhanced
        }
        _ => Tier::Baseline,
    };
    Probe {
        frames: times.len(),
        slowest,
        median,
        interval,
        chosen,
    }
}

/// Chooses the tier the client starts in, for the setting `graphics`, measuring when it is
/// Automatic, with `verdict` replacing the measurement's verdict where given. Returns the
/// choice for the host and the frame log's line.
pub fn choose(
    renderer: &mut Renderer,
    opening: Opening,
    graphics: Graphics,
    verdict: Option<Verdict>,
    data: Arc<Data>,
) -> (Chosen, Tiered) {
    let started = Instant::now();
    let enhanced_available = renderer.enhanced_available();
    let interval = Duration::from_secs_f64(1.0 / f64::from(opening.display_hz.max(1.0)));
    let measurement = (graphics == Graphics::Automatic).then(|| {
        let size = Size {
            width: opening.width as f32 / opening.scale,
            height: opening.height as f32 / opening.scale,
        };
        probe(renderer, size, opening.scale, opening.display_hz, data)
    });
    let automatic = measurement.map_or(Tier::Baseline, |probe| match verdict {
        Some(Verdict::Pass) => Tier::Enhanced,
        Some(Verdict::Fail) => Tier::Baseline,
        None => probe.chosen,
    });
    let chosen = Chosen::new(graphics, enhanced_available, automatic);
    if !enhanced_available && (graphics == Graphics::Enhanced || automatic == Tier::Enhanced) {
        eprintln!(
            "vellum: the Enhanced tier was chosen, but this GPU cannot draw it (no four-sample \
             multisampling, or a downlevel device), so the tier is Baseline"
        );
    }
    let tiered = Tiered {
        setting: word(graphics).to_owned(),
        slowest_ms: measurement
            .and_then(|probe| probe.slowest)
            .map(|slowest| slowest.as_secs_f64() * 1e3),
        median_ms: measurement
            .and_then(|probe| probe.median)
            .map(|median| median.as_secs_f64() * 1e3),
        took_ms: started.elapsed().as_secs_f64() * 1e3,
        probe_frames: measurement.map(|probe| probe.frames),
        interval_ms: interval.as_secs_f64() * 1e3,
        tier: match chosen.tier() {
            Tier::Baseline => "baseline",
            Tier::Enhanced => "enhanced",
        }
        .to_owned(),
    };
    (chosen, tiered)
}

/// The frame log's `tier` line, once the host's setup has chosen the tier.
pub(crate) type Pending = Rc<RefCell<Option<Tiered>>>;

/// The host's graphics setup, which chooses the tier for the graphics setting of
/// `settings` (Automatic without any) with `choose`, and where it leaves the frame log's line
/// for the app's feed to write once the log exists.
pub(crate) fn setup(
    settings: Option<&Settings>,
    verdict: Option<Verdict>,
    data: Arc<Data>,
) -> (
    impl FnOnce(&mut Renderer, Opening) -> Chosen + use<>,
    Pending,
) {
    let graphics = settings.map_or(Graphics::Automatic, |settings| settings.graphics);
    let pending = Pending::default();
    let tiered = Rc::clone(&pending);
    let setup = move |renderer: &mut Renderer, opening: Opening| {
        let (chosen, line) = choose(renderer, opening, graphics, verdict, data);
        *tiered.borrow_mut() = Some(line);
        chosen
    };
    (setup, pending)
}

/// The word the command line and the frame log use for `graphics`.
#[must_use]
pub fn word(graphics: Graphics) -> &'static str {
    match graphics {
        Graphics::Automatic => "automatic",
        Graphics::Baseline => "baseline",
        Graphics::Enhanced => "enhanced",
    }
}

/// The setting `word` names, as `--tier` writes it.
#[must_use]
pub fn graphics(word: &str) -> Option<Graphics> {
    [Graphics::Automatic, Graphics::Baseline, Graphics::Enhanced]
        .into_iter()
        .find(|graphics| self::word(*graphics) == word)
}

#[cfg(test)]
mod tests {
    use super::{Duration, PROBE_BUDGET, Tier, judge, sample};

    #[test]
    fn the_mobile_probe_uses_the_display_interval_and_tolerates_two_slow_draws() {
        let tuning = crate::data::embedded().unwrap().tier_probe;
        assert_eq!(tuning.mobile_frames.unwrap().get(), 5);
        let times = [6, 12, 6, 14, 6].map(Duration::from_millis);
        let at = |hz| judge(&times, Duration::from_secs_f64(1.0 / hz), tuning.share);
        let measurement = at(60.0);
        assert_eq!(measurement.chosen, Tier::Enhanced);
        assert_eq!(measurement.median, Some(Duration::from_millis(6)));
        assert_eq!(measurement.slowest, Some(Duration::from_millis(14)));
        assert_eq!(at(120.0).chosen, Tier::Baseline);
    }

    #[test]
    fn sixty_hz_probe_chooses_enhanced_at_7_28_ms_and_baseline_when_slow() {
        let tuning = crate::data::embedded().unwrap().tier_probe;
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let ipad_times = [7_100, 7_200, 7_280, 7_500, 7_764].map(Duration::from_micros);
        let ipad = judge(&ipad_times, interval, tuning.share);
        assert_eq!(ipad.chosen, Tier::Enhanced);
        assert_eq!(ipad.median, Some(Duration::from_micros(7_280)));

        let slow_times = [10_200, 10_500, 11_000, 11_400, 12_000].map(Duration::from_micros);
        assert_eq!(
            judge(&slow_times, interval, tuning.share).chosen,
            Tier::Baseline
        );
    }

    /// The bar at 120 Hz with the repository's share (60% of 8.33 ms, 5.0 ms).
    fn verdict(over: usize) -> Tier {
        let share = crate::data::embedded().unwrap().tier_probe.share;
        let interval = Duration::from_secs_f64(1.0 / 120.0);
        let mut times = vec![Duration::from_micros(1500); 30 - over];
        times.extend(std::iter::repeat_n(Duration::from_millis(9), over));
        judge(&times, interval, share).chosen
    }

    #[test]
    fn one_slow_frame_in_thirty_still_chooses_enhanced() {
        assert_eq!(verdict(1), Tier::Enhanced);
    }

    #[test]
    fn most_frames_over_the_bar_choose_baseline() {
        assert_eq!(verdict(16), Tier::Baseline);
        assert_eq!(verdict(0), Tier::Enhanced);
    }

    #[test]
    fn probe_stops_early_once_baseline_is_decided() {
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let mut drawn = 0;
        let result = sample(30, interval, 0.3333, PROBE_BUDGET, || {
            drawn += 1;
            Duration::from_millis(20)
        });
        assert_eq!(drawn, 15, "stops as soon as half the frames miss the bar");
        assert_eq!(result.frames, 30);
        assert_eq!(result.chosen, Tier::Baseline);
        assert_eq!(result.median, Some(Duration::from_millis(20)));
    }

    #[test]
    fn probe_stops_at_time_budget_on_slow_renderer() {
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let mut drawn = 0;
        let result = sample(30, interval, 0.3333, PROBE_BUDGET, || {
            drawn += 1;
            Duration::from_millis(500)
        });
        assert_eq!(
            drawn, 2,
            "a 500 ms software frame stops at the 1 s budget instead of drawing 30 frames"
        );
        assert_eq!(result.frames, 30);
        assert_eq!(result.chosen, Tier::Baseline);
        assert_eq!(result.median, Some(Duration::from_millis(500)));
        assert_eq!(result.slowest, Some(Duration::from_millis(500)));
    }

    #[test]
    fn probe_draws_at_least_one_frame_even_when_slower_than_budget() {
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let mut drawn = 0;
        let result = sample(30, interval, 0.3333, PROBE_BUDGET, || {
            drawn += 1;
            Duration::from_secs(2)
        });
        assert_eq!(drawn, 1);
        assert_eq!(result.frames, 30);
        assert_eq!(result.chosen, Tier::Baseline);
        assert_eq!(result.median, Some(Duration::from_secs(2)));
    }

    #[test]
    fn probe_budget_stays_well_below_hang_watchdog_threshold() {
        assert!(
            PROBE_BUDGET * 4 <= vellum_telemetry::hang::HANG_AFTER,
            "the probe budget must leave ample headroom below the hang watchdog"
        );
    }

    #[test]
    fn probe_draws_all_configured_frames_when_fast() {
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let mut drawn = 0;
        let result = sample(30, interval, 0.3333, PROBE_BUDGET, || {
            drawn += 1;
            Duration::from_millis(2)
        });
        assert_eq!(drawn, 30);
        assert_eq!(result.frames, 30);
        assert_eq!(result.chosen, Tier::Enhanced);
        assert_eq!(result.median, Some(Duration::from_millis(2)));
    }
}
