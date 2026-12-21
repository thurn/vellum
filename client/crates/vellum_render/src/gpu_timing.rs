//! Observes scene submission completions and samples GPU timestamps for each render pass.
//! The render thread uses fixed queues and query buffers. Only the worker waits or maps.
//! Dropping the `GpuTimer` stops the worker and joins it, so its clone of the device is
//! released before the drop returns.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant};

use vellum_threads::{Handle, spawn_named};

const MAX_TRACKED: usize = 16;
const QUERY_SLOTS: usize = 4;
const QUERY_STRIDE: u64 = 8;
const QUERY_COUNT: u32 = 2 * GpuPass::COUNT as u32;
// The menu shadow and emission can run independently. A backdrop can also split the
// flat layer. Give each part its own pair and resolve the second set only when needed.
const PARTS: usize = 2;
const QUERY_BYTES: u64 = QUERY_COUNT as u64 * wgpu::QUERY_SIZE as u64;
const SET_STRIDE: u64 = QUERY_BYTES.next_multiple_of(wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT);

/// The index of each measurement in `GpuCompletion::pass_gpu_ns`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPass {
    Shadow,
    Main,
    Bloom,
    PanelBlur,
    FlatLayer,
    Menu,
}

impl GpuPass {
    pub const COUNT: usize = 6;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuCompletion {
    pub tick: u64,
    pub submit_ns: u64,
    pub observed_ns: u64,
    /// Skipped passes and unavailable measurements have no duration.
    pub pass_gpu_ns: [Option<u64>; GpuPass::COUNT],
    /// The sum of the available durations, or `None` without a measurement. Passes
    /// can overlap, so this can exceed the elapsed time for the frame.
    pub total_gpu_ns: Option<u64>,
    pub main_pass_gpu_ns: Option<u64>,
    pub main_pass_sampled: bool,
}

pub struct GpuTimer {
    epoch: Instant,
    queries: [Option<Arc<Query>>; QUERY_SLOTS],
    sequence: Cell<u64>,
    pending: Arc<AtomicU32>,
    /// `None` only while the timer drops: closing it ends the worker.
    submitted: Option<SyncSender<Submitted>>,
    finished: Receiver<GpuCompletion>,
    worker: Option<Handle<()>>,
}

pub(crate) struct Work {
    tick: u64,
    query: Option<Arc<Query>>,
    used: [Cell<u8>; PARTS],
}

struct Submitted {
    work: Work,
    index: wgpu::SubmissionIndex,
    submit_ns: u64,
}

struct Query {
    stamps: [wgpu::QuerySet; PARTS],
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    busy: AtomicBool,
}

impl GpuTimer {
    pub(crate) fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        epoch: Instant,
        worker_setup: fn(),
    ) -> Self {
        let queries = std::array::from_fn(|_| {
            device
                .features()
                .contains(wgpu::Features::TIMESTAMP_QUERY)
                .then(|| Arc::new(Query::new(&device)))
        });
        let pending = Arc::new(AtomicU32::new(0));
        let count = Arc::clone(&pending);
        let (submitted, work) = sync_channel(MAX_TRACKED);
        let (done, finished) = sync_channel(2 * MAX_TRACKED);
        let worker = spawn_named("scene GPU timing", move || {
            worker_setup();
            let period = f64::from(queue.get_timestamp_period());
            for item in work {
                let sample = observe(&device, &queue, period, epoch, &item);
                count.fetch_sub(1, Ordering::Relaxed);
                if let Some(sample) = sample {
                    let _ = done.try_send(sample);
                }
            }
        });
        Self {
            epoch,
            queries,
            sequence: Cell::new(0),
            pending,
            submitted: Some(submitted),
            finished,
            worker: Some(worker),
        }
    }

    pub fn drain(&self, mut receive: impl FnMut(GpuCompletion)) {
        self.finished.try_iter().for_each(&mut receive);
    }

    pub(crate) fn begin(&self, tick: u64) -> Option<Work> {
        if self.pending.load(Ordering::Relaxed) >= MAX_TRACKED as u32 {
            return None;
        }
        let sequence = self.sequence.get();
        self.sequence.set(sequence + 1);
        let query = if sequence.is_multiple_of(QUERY_STRIDE) {
            self.queries
                .iter()
                .flatten()
                .find(|slot| !slot.busy.swap(true, Ordering::Acquire))
                .cloned()
        } else {
            None
        };
        Some(Work {
            tick,
            query,
            used: Default::default(),
        })
    }

    pub(crate) fn now(&self) -> u64 {
        self.epoch.elapsed().as_nanos() as u64
    }

    pub(crate) fn submitted(
        &self,
        work: Work,
        index: wgpu::SubmissionIndex,
        submit_ns: u64,
    ) -> Option<u32> {
        let pending = self.pending.fetch_add(1, Ordering::Relaxed);
        // The host is the sole producer and checks capacity in begin. If the worker exits,
        // leave its abandoned query slot unavailable so it cannot be reused while on the GPU.
        let sent = self.submitted.as_ref().is_some_and(|submitted| {
            submitted
                .try_send(Submitted {
                    work,
                    index,
                    submit_ns,
                })
                .is_ok()
        });
        if sent {
            Some(pending)
        } else {
            self.pending.fetch_sub(1, Ordering::Relaxed);
            None
        }
    }
}

impl Drop for GpuTimer {
    /// Closes the worker's queue and waits for it to observe the submissions already queued, so
    /// that its clone of the device is released before the renderer's.
    fn drop(&mut self) {
        self.submitted = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Work {
    pub(crate) fn pass_timestamps(
        &self,
        pass: GpuPass,
    ) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let query = self.query.as_ref()?;
        let bit = 1 << pass as u32;
        let (part, used) = self
            .used
            .iter()
            .enumerate()
            .find(|(_, used)| used.get() & bit == 0)?;
        used.set(used.get() | bit);
        let start = 2 * pass as u32;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &query.stamps[part],
            beginning_of_pass_write_index: Some(start),
            end_of_pass_write_index: Some(start + 1),
        })
    }
}

/// For dependent passes, measure from the first write to the last read of its result.
pub(crate) fn split_timestamps(
    writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> [Option<wgpu::RenderPassTimestampWrites<'_>>; 2] {
    let Some(mut end) = writes else {
        return [None, None];
    };
    let mut start = end.clone();
    start.end_of_pass_write_index = None;
    end.beginning_of_pass_write_index = None;
    [Some(start), Some(end)]
}

impl Query {
    fn new(device: &wgpu::Device) -> Self {
        let stamps = std::array::from_fn(|_| {
            device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("render pass timestamps"),
                ty: wgpu::QueryType::Timestamp,
                count: QUERY_COUNT,
            })
        });
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("render pass timing"),
                size: SET_STRIDE * PARTS as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        Self {
            stamps,
            resolve: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
            busy: AtomicBool::new(false),
        }
    }

    fn resolve(&self, encoder: &mut wgpu::CommandEncoder, used: [u8; PARTS]) {
        for (part, mask) in used.into_iter().enumerate() {
            if mask != 0 {
                let offset = part as u64 * SET_STRIDE;
                encoder.resolve_query_set(
                    &self.stamps[part],
                    0..QUERY_COUNT,
                    &self.resolve,
                    offset,
                );
                encoder.copy_buffer_to_buffer(
                    &self.resolve,
                    offset,
                    &self.read,
                    offset,
                    Some(QUERY_BYTES),
                );
            }
        }
    }

    fn read(&self, period: f64, used: [u8; PARTS]) -> [Option<u64>; GpuPass::COUNT] {
        let Ok(view) = self.read.slice(..).get_mapped_range() else {
            return [None; GpuPass::COUNT];
        };
        let mut times = [None; GpuPass::COUNT];
        let (sets, _) = view.as_chunks::<{ SET_STRIDE as usize }>();
        for (bytes, mask) in sets.iter().zip(used) {
            let stamps: &[u64] = bytemuck::cast_slice(bytes);
            for (i, time) in times.iter_mut().enumerate() {
                // Unwritten pairs can still hold a previous frame's timestamps.
                if mask & (1 << i) == 0 {
                    continue;
                }
                let [start, end] = [stamps[2 * i], stamps[2 * i + 1]];
                if start != 0 && end > start && end != u64::MAX && period > 0.0 {
                    let ns = ((end - start) as f64 * period) as u64;
                    *time = Some(ns.saturating_add(time.unwrap_or(0)));
                }
            }
        }
        times
    }
}

fn wait_for_submission(device: &wgpu::Device, index: &wgpu::SubmissionIndex) -> Option<()> {
    loop {
        match device.poll(wgpu::PollType::Wait {
            submission_index: Some(index.clone()),
            timeout: Some(Duration::ZERO),
        }) {
            Ok(_) => return Some(()),
            Err(wgpu::PollError::Timeout) => std::thread::sleep(Duration::from_millis(1)),
            Err(_) => return None,
        }
    }
}

fn observe(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    period: f64,
    epoch: Instant,
    item: &Submitted,
) -> Option<GpuCompletion> {
    // Sleep until 4 ms after `submit_ns` before the first poll, then poll every millisecond.
    // The main pass takes about 4.7 ms of GPU time at the median and a submission finishes
    // 10.8 ms after it is submitted at the median, so this costs the measurement nothing in
    // most frames while taking wgpu's lock less often. Check the fence without holding wgpu's
    // resource guard while the GPU is still working; the observed time includes the sampling
    // delay as well as CPU submission and GPU queueing.
    let first_poll = Duration::from_nanos(item.submit_ns) + Duration::from_millis(4);
    if let Some(delay) = first_poll.checked_sub(epoch.elapsed()) {
        std::thread::sleep(delay);
    }
    wait_for_submission(device, &item.index)?;
    let observed_ns = epoch.elapsed().as_nanos() as u64;
    let used = item.work.used.each_ref().map(Cell::get);
    let pass_gpu_ns = if let Some(query) = &item.work.query {
        // Metal can resolve a counter before the last fragment stage writes it, leaving
        // the previous frame's end timestamp. Resolve only after the scene has finished.
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        query.resolve(&mut encoder, used);
        let index = queue.submit([encoder.finish()]);
        let (ready, mapped) = sync_channel(1);
        query
            .read
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |status| {
                let _ = ready.try_send(status.is_ok());
            });
        wait_for_submission(device, &index)?;
        let times = if mapped.recv_timeout(Duration::from_secs(1)).ok() == Some(true) {
            query.read(period, used)
        } else {
            [None; GpuPass::COUNT]
        };
        query.read.unmap();
        query.busy.store(false, Ordering::Release);
        times
    } else {
        [None; GpuPass::COUNT]
    };
    Some(GpuCompletion {
        tick: item.work.tick,
        submit_ns: item.submit_ns,
        observed_ns,
        main_pass_gpu_ns: pass_gpu_ns[GpuPass::Main as usize],
        main_pass_sampled: used[0] & (1 << GpuPass::Main as u32) != 0,
        total_gpu_ns: pass_gpu_ns
            .into_iter()
            .flatten()
            .reduce(u64::saturating_add),
        pass_gpu_ns,
    })
}

impl crate::Renderer {
    pub(crate) fn submit(
        &mut self,
        mut encoder: wgpu::CommandEncoder,
        timing: Option<(&GpuTimer, &mut Option<u32>, Work)>,
        finish_count: bool,
    ) {
        if finish_count && let Some(counter) = &self.counter {
            counter.resolve(&mut encoder);
        }
        let buffer = encoder.finish();
        let at = timing.as_ref().map_or(0, |(timer, _, _)| timer.now());
        let submission = self.queue.submit([buffer]);
        if let Some((timer, pending, work)) = timing {
            *pending = timer.submitted(work, submission.clone(), at);
        }
        self.slots.submitted(submission);
    }
}
