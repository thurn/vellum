//! The native surface host's renderer and what it draws in: the platform's surface or an
//! offscreen target. It samples the GPU's time for the main render pass where the device has
//! timestamp queries, so that the rate rule can tell a slow GPU from the window server holding
//! presentation to a lower cadence (`crate::rate`).

use std::time::Instant;

use kit_frame::frame::Frame;
use vellum_render::{DrawFailure, GpuTimer, Presented, Readback, Renderer, Surface, Target};

use crate::frames::{Draw, FrameLoop, Shown, Ticks};
use crate::timing::{GpuTiming, Timing};

/// How many consecutive lost presents trigger a `Request::Reload`.
const LOST_PRESENTS_FOR_RELOAD: u8 = 2;

/// The renderer and what it draws in.
pub(super) struct Screen {
    /// First, because fields drop in order: the timer's worker holds a clone of the device and
    /// is joined when the timer drops, before the renderer's device goes.
    gpu: Option<GpuTimer>,
    pub(super) renderer: Renderer,
    pub(super) output: Output,
    /// Consecutive frames whose present reported `DrawFailure::Lost` or `DrawFailure::DeviceLost`.
    pub(super) consecutive_lost: u8,
    /// Set once two consecutive presents are lost; the screen stops drawing until the host reloads.
    pub(super) reload_requested: bool,
    /// True until `NativeSurface::next_request` hands out the single `Request::Reload`.
    pending_reload: bool,
    /// The drawable the last frame went to (`Draw::drawable`).
    drawable: Option<u64>,
    /// The frames drawn, which number the GPU timer's samples.
    drawn: u64,
}

impl Screen {
    pub(super) fn new(renderer: Renderer, output: Output) -> Self {
        // Without timestamp queries a timer would only watch completions nobody reads.
        let gpu = renderer
            .samples_gpu_time()
            .then(|| renderer.gpu_timer(Instant::now(), crate::threads::interactive_thread));
        Self {
            gpu,
            renderer,
            output,
            consecutive_lost: 0,
            reload_requested: false,
            pending_reload: false,
            drawable: None,
            drawn: 0,
        }
    }

    /// Hands the GPU timer's finished samples to the frame loop, whose rate rule reads the
    /// main pass's time (`FrameLoop::note_timing`).
    pub(super) fn drain(&self, frames: &mut FrameLoop<impl Ticks>) {
        if let Some(gpu) = &self.gpu {
            gpu.drain(|sample| {
                frames.note_timing(&Timing::Gpu(GpuTiming {
                    sequence: sample.tick,
                    submit_ns: sample.submit_ns,
                    observed_ns: sample.observed_ns,
                    main_pass_gpu_ns: sample.main_pass_gpu_ns,
                    main_pass_sampled: sample.main_pass_sampled,
                }));
            });
        }
    }

    fn record_shown(&mut self) {
        self.consecutive_lost = 0;
    }

    fn record_loss(&mut self) {
        self.consecutive_lost = self.consecutive_lost.saturating_add(1);
        if self.consecutive_lost >= LOST_PRESENTS_FOR_RELOAD && !self.reload_requested {
            self.reload_requested = true;
            self.pending_reload = true;
        }
    }

    pub(super) fn needs_retry(&self) -> bool {
        self.consecutive_lost > 0 && !self.reload_requested
    }

    pub(super) fn take_reload(&mut self) -> bool {
        std::mem::take(&mut self.pending_reload)
    }
}

/// What frames are drawn in.
pub(super) enum Output {
    /// The platform's surface, while it has given one.
    Surface(Option<Surface>),
    /// An offscreen target, for a host or test with no view.
    Target(Target),
}

impl Draw for Screen {
    fn draw(&mut self, frame: &Frame) -> Option<Shown> {
        if self.reload_requested {
            return None;
        }
        let started = Instant::now();
        self.drawable = None;
        match &mut self.output {
            Output::Surface(surface) => {
                let surface = surface.as_mut()?;
                self.drawn += 1;
                let timing = self.gpu.as_ref().map(|gpu| (gpu, self.drawn));
                match self.renderer.present_timed(frame, surface, || {}, timing) {
                    Presented::Shown {
                        waited,
                        present_cpu,
                        drawable,
                        ..
                    } => {
                        self.record_shown();
                        self.drawable = drawable;
                        let waited = waited.as_nanos() as u64;
                        let presented = present_cpu.as_nanos() as u64;
                        let total = started.elapsed().as_nanos() as u64;
                        Some(Shown {
                            waited,
                            encoded: total.saturating_sub(waited).saturating_sub(presented),
                            presented,
                        })
                    }
                    Presented::Skipped {
                        reason: DrawFailure::Lost | DrawFailure::DeviceLost,
                        ..
                    } => {
                        self.record_loss();
                        None
                    }
                    Presented::Skipped { .. } => {
                        self.consecutive_lost = 0;
                        None
                    }
                }
            }
            Output::Target(_)
                if self.renderer.fault().is_some() || self.renderer.take_test_lost_present() =>
            {
                self.record_loss();
                None
            }
            Output::Target(target) => {
                self.renderer.render(frame, target);
                self.record_shown();
                Some(Shown {
                    waited: 0,
                    encoded: started.elapsed().as_nanos() as u64,
                    presented: 0,
                })
            }
        }
    }

    fn capture(&mut self, frame: &Frame) -> Option<Result<Readback, String>> {
        match &self.output {
            Output::Surface(surface) => {
                Some(self.renderer.read_back_frame(frame, surface.as_ref()?))
            }
            Output::Target(target) => Some(self.renderer.read_back(target)),
        }
    }

    fn renderer(&mut self) -> Option<&mut Renderer> {
        Some(&mut self.renderer)
    }

    fn drawable(&self) -> Option<u64> {
        self.drawable
    }

    fn presentations(&mut self, into: &mut Vec<vellum_render::Presentation>) {
        if let Output::Surface(Some(surface)) = &self.output {
            surface.take_presentations(into);
        }
    }
}
