//! A Vulkan or Direct3D driver can spend many seconds compiling the Enhanced pipelines.
//! Present Start with Baseline first and keep drawing it while the driver works.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use vellum_threads::{Handle, spawn_named};

use super::{Enhanced, PanelBlur, Renderer};

pub(super) enum Warmup {
    Idle,
    Pending,
    Building(Job),
}

impl Warmup {
    pub(super) fn new(device: &wgpu::Device, defer: bool) -> Self {
        if defer && wgpu::Limits::default().check_limits(&device.limits()) {
            Self::Pending
        } else {
            Self::Idle
        }
    }

    pub(super) fn pending(&self) -> bool {
        !matches!(self, Self::Idle)
    }
}

pub(super) struct Job {
    worker: Option<Handle<()>>,
    ready: Receiver<(Enhanced, PanelBlur)>,
    /// Tells the worker to skip the pipelines it has not started.
    stop: Arc<AtomicBool>,
}

impl Drop for Job {
    fn drop(&mut self) {
        // A library swap must not unload the compiler thread's code while it is running, and
        // a closing window must not wait for every pipeline still to be built.
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Renderer {
    /// Whether the host should postpone choosing a tier until after the first present.
    #[must_use]
    pub fn enhanced_pending(&self) -> bool {
        self.warmup.pending()
    }

    /// Called after the first successful present. Only the worker creates pipelines.
    /// It borrows no frame data and never writes to the live uniform buffers.
    pub fn start_enhanced(&mut self, wake: impl FnOnce() + Send + 'static) {
        if !matches!(self.warmup, Warmup::Pending) {
            return;
        }
        let device = self.device.clone();
        let format = self.format;
        let layout = self.layout.clone();
        let uniforms: Vec<_> = self.slots.uniforms().cloned().collect();
        let lighting = self.lighting;
        let (send, ready) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let worker = spawn_named("Enhanced pipelines", move || {
            if let Some(enhanced) = Enhanced::new_until(
                &device,
                format,
                &layout,
                uniforms.iter(),
                lighting,
                &stopped,
            ) {
                let _ = send.send((enhanced, PanelBlur::new(&device, format)));
            }
            drop(send);
            wake();
        });
        self.warmup = Warmup::Building(Job {
            worker: Some(worker),
            ready,
            stop,
        });
    }

    /// Installs the finished pipelines between frames. Returns true exactly once, when
    /// the host can run its ordinary tier selection against the renderer.
    pub fn finish_enhanced(&mut self) -> bool {
        let Warmup::Building(job) = &self.warmup else {
            return false;
        };
        match job.ready.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {}
            Ok((enhanced, blur)) => {
                self.enhanced = Some(enhanced);
                self.panel_blur = Some(blur);
                self.set_lighting(self.lighting);
            }
        }
        self.warmup = Warmup::Idle;
        true
    }
}

#[cfg(test)]
mod tests {
    use kit_base::data::lighting::Lighting;

    use super::{AtomicBool, Enhanced};
    use crate::renderer::{Limits, Renderer};

    #[test]
    fn a_stopped_build_leaves_the_remaining_pipelines() {
        let text = include_str!("../../../../../data/client/lighting.json");
        let lighting = Lighting::parse(text).unwrap();
        let renderer = Renderer::headless(Limits::Deferred, lighting).unwrap();
        assert!(renderer.enhanced_pending());
        let build = |stop| {
            Enhanced::new_until(
                &renderer.device,
                renderer.format,
                &renderer.layout,
                renderer.slots.uniforms(),
                lighting,
                &AtomicBool::new(stop),
            )
        };
        assert!(build(true).is_none());
        assert!(build(false).is_some());
    }
}
