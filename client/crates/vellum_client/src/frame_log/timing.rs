//! Joins late frames with their host timing records and asynchronous GPU results.

use vellum_host::timing::{GpuTiming, Timing};

use super::{FrameLog, Late, Line, ms};
use crate::field::GPU_HISTORY;

pub(super) struct PendingLate {
    line: Box<Late>,
    sequence: Option<u64>,
}

impl FrameLog {
    /// Records one of the host's timing records. A frame's record completes the late line
    /// `frame` held back for it.
    pub fn timing(&mut self, event: &Timing) {
        if let Timing::Gpu(gpu) = event {
            self.breakdown.gpu(gpu);
            self.gpu_late(gpu);
        }
        if let Timing::Change(change) = event {
            self.send(Line::PacingChange(*change));
        }
        if let Timing::Frame(frame) = event
            && frame.cpu.is_some()
            && frame
                .tick
                .target_ns
                .is_some_and(|target| i64::try_from(frame.finished_ns).unwrap_or(i64::MAX) > target)
        {
            self.summary.missed_target += 1;
            if self.held {
                self.summary.dragging.missed_target += 1;
            }
        }
        let Some(trace) = &mut self.trace else {
            return;
        };
        let mut windows = [trace.record(event), None];
        let mut late = None;
        if let Timing::Frame(frame) = event
            && let Some(mut line) = self.pending.take()
        {
            (line.line.previous, line.line.frame) = trace.last_two_frames();
            windows[1] = trace.late(frame.finished_ns);
            late = Some(line);
        }
        for window in windows.into_iter().flatten() {
            self.send(Line::TimingWindow(window));
        }
        if let Some(late) = late {
            self.wait_for_gpu(late);
        }
    }

    pub(super) fn late(&mut self, line: Box<Late>, sequence: Option<u64>) {
        let late = PendingLate { line, sequence };
        // The desktop host supplies the frame's trace record after the frame callback.
        if self.trace.is_some() {
            self.pending = Some(late);
        } else {
            self.wait_for_gpu(late);
        }
    }

    pub(super) fn send_pending(&mut self) {
        if let Some(late) = self.pending.take() {
            self.wait_for_gpu(late);
        }
    }

    fn wait_for_gpu(&mut self, late: PendingLate) {
        if let Some(sequence) = late.sequence {
            self.awaiting_gpu.push_back((sequence, late.line));
        } else {
            self.send(Line::Late(late.line));
        }
    }

    fn gpu_late(&mut self, gpu: &GpuTiming) {
        let gpu_ms = gpu.total_gpu_ns.map(ms);
        // The worker reports completions in submission order. An earlier submission that
        // did not report a completion by now will have no GPU time.
        while self
            .awaiting_gpu
            .front()
            .is_some_and(|(sequence, _)| *sequence <= gpu.sequence)
        {
            if let Some((sequence, mut late)) = self.awaiting_gpu.pop_front() {
                if sequence == gpu.sequence {
                    late.gpu_ms = gpu_ms;
                }
                self.send(Line::Late(late));
            }
        }
        if let Some(pending) = &mut self.pending
            && pending.sequence == Some(gpu.sequence)
        {
            pending.line.gpu_ms = gpu_ms;
            pending.sequence = None;
        }
    }

    pub(super) fn expire_late(&mut self, sequence: Option<u64>) {
        let Some(sequence) = sequence else {
            return;
        };
        // Bound the queue even when no completions arrive (for example after a GPU fault).
        while self
            .awaiting_gpu
            .front()
            .is_some_and(|(oldest, _)| sequence.saturating_sub(*oldest) >= GPU_HISTORY as u64)
        {
            self.send_oldest_late();
        }
    }

    pub(super) fn flush_late(&mut self) {
        self.send_pending();
        while !self.awaiting_gpu.is_empty() {
            self.send_oldest_late();
        }
    }

    fn send_oldest_late(&mut self) {
        if let Some((_, late)) = self.awaiting_gpu.pop_front() {
            self.send(Line::Late(late));
        }
    }
}
