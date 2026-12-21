//! Histograms shared by the run log and the per-screen telemetry.

use vellum_host::Ticked;
use vellum_host::timing::GpuTiming;
use vellum_render::GpuPass;
use vellum_telemetry::FrameBreakdown;

use super::Histogram;

/// How many recent GPU submissions to keep for matching completions. The renderer
/// tracks up to 16 at a time, and a tick can skip submitting a frame.
pub(crate) const GPU_HISTORY: usize = 32;

#[derive(Default)]
pub(crate) struct FrameBreakdownTimes(Option<Box<Histograms>>);

#[derive(Default)]
struct Histograms {
    client: Histogram,
    waited: Histogram,
    encoded: Histogram,
    gpu: Histogram,
    passes: [Histogram; GpuPass::COUNT],
}

impl FrameBreakdownTimes {
    pub(super) fn prepare(&mut self) {
        self.histograms();
    }

    fn histograms(&mut self) -> &mut Histograms {
        self.0.get_or_insert_default()
    }

    pub(crate) fn frame(&mut self, ticked: &Ticked) {
        let histograms = self.histograms();
        histograms.client.record(ticked.client);
        if let Some(shown) = ticked.shown {
            histograms.waited.record(shown.waited);
            histograms.encoded.record(shown.work());
        }
    }

    pub(crate) fn gpu(&mut self, gpu: &GpuTiming) {
        let histograms = self.histograms();
        if let Some(ns) = gpu.total_gpu_ns {
            histograms.gpu.record(ns);
        }
        for (histogram, ns) in histograms.passes.iter_mut().zip(gpu.pass_gpu_ns) {
            if let Some(ns) = ns {
                histogram.record(ns);
            }
        }
    }

    pub(super) fn reset(&mut self) {
        if let Some(histograms) = &mut self.0 {
            **histograms = Histograms::default();
        }
    }

    pub(crate) fn summary(&self) -> FrameBreakdown {
        let Some(histograms) = &self.0 else {
            return FrameBreakdown::default();
        };
        let triplet =
            |histogram: &Histogram| histogram.percentiles(1).map(|p| [p.p50, p.p95, p.p99]);
        let passes: std::collections::BTreeMap<_, _> = [
            (GpuPass::Shadow, "shadow"),
            (GpuPass::Main, "main"),
            (GpuPass::Bloom, "bloom"),
            (GpuPass::PanelBlur, "panel_blur"),
            (GpuPass::FlatLayer, "flat_layer"),
            (GpuPass::Menu, "menu"),
        ]
        .into_iter()
        .filter_map(|(pass, name)| {
            let p = histograms.passes[pass as usize].percentiles(1)?;
            Some((name.to_owned(), [p.p50, p.p95]))
        })
        .collect();
        FrameBreakdown {
            client_ms: triplet(&histograms.client),
            waited_ms: triplet(&histograms.waited),
            encoded_ms: triplet(&histograms.encoded),
            gpu_ms: triplet(&histograms.gpu),
            gpu_passes_ms: (!passes.is_empty()).then_some(passes),
        }
    }
}
