//! Draws a frame that holds only an overlay over the frame held beneath it (`Frame::under`), as
//! the bug report draws its controls over the frame that was on screen when it opened: the held
//! frame is drawn first, as it would be alone, and the overlay's records over it.

use kit_base::atlas::Tier;
use kit_frame::frame::Frame;

use super::composition::FinalPass;
use super::{Drawn, Renderer};
use crate::draw::{Draws, over_pass};
use crate::scale::{self, SceneSize, Upscale};

impl Renderer {
    /// Draws `under` into `view`, then `frame`'s records over it. `write_scene` has already
    /// written `frame`'s records; they are written again after `under`'s, which take the slot
    /// first.
    pub(super) fn render_over_under(
        &mut self,
        frame: &Frame,
        under: &Frame,
        view: &wgpu::TextureView,
        size: SceneSize,
        timing: Option<(&crate::GpuTimer, u64, &mut Option<u32>)>,
    ) -> Drawn {
        self.slots.skip();
        let scaled = size.raster != size.display;
        let split = self.is_split_enhanced(under, size);
        let target = scaled.then(|| {
            let upscale = self
                .upscale
                .get_or_insert_with(|| Upscale::new(&self.device, self.format));
            upscale
                .blit
                .target(&self.device, self.format, size.raster, &upscale.sampler)
        });
        let scene = target.as_ref().unwrap_or(view);
        self.fit_card_mesh(under.card);
        let Some(kept) = self.write_scene_with(under, size, split) else {
            return Drawn::default();
        };
        let (under_view, under_last) = if split {
            (view, FinalPass::Split { scene, defer: true })
        } else {
            (scene, FinalPass::Defer)
        };
        let mut drawn = self.encode_scene(under, kept, under_view, size, None, under_last);
        let (over_size, over_view, over_last) = if split {
            (
                SceneSize::new(size.display, scale::FULL),
                view,
                FinalPass::Direct,
            )
        } else {
            let last = if scaled {
                FinalPass::Upscale(view)
            } else {
                FinalPass::Direct
            };
            (size, scene, last)
        };
        let Some(kept) = self.write_scene_with(frame, over_size, false) else {
            return drawn;
        };
        drawn.draw_calls += self.encode_over(frame, kept, over_view, over_size, timing, over_last);
        drawn
    }

    /// Encodes and submits `frame`'s first `kept` records over what `view` holds, from the slot
    /// `write_scene` just filled, and returns how many draw calls it took.
    fn encode_over(
        &mut self,
        frame: &Frame,
        kept: u32,
        view: &wgpu::TextureView,
        size: SceneSize,
        timing: Option<(&crate::GpuTimer, u64, &mut Option<u32>)>,
        last: FinalPass<'_>,
    ) -> u32 {
        let [width, height] = size.raster;
        let enhanced = frame.tier == Tier::Enhanced && self.enhanced.is_some();
        let depth = self.depth_view(width, height);
        let work = timing
            .as_ref()
            .and_then(|(timer, tick, _)| timer.begin(*tick));
        let draws = Draws {
            frame,
            lit: None,
            table: None,
            menu: self.menu.as_ref().filter(|_| !frame.menu_faces.is_empty()),
            kept,
            slot: self.slots.take(),
            vertices: &self.vertices,
            indices: &self.indices,
            ranges: &self.ranges,
            width,
            height,
            display: size.display,
            timing: work.as_ref(),
        };
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        // The menu shadow map and emission still hold the held frame's faces, which `under`
        // just drew. Shaded with them, the overlay's faces took the shadows of the controls
        // beneath, such as a dark rounded rectangle from the main menu's Single Player button
        // across the Report bug window's text field. Cast the overlay's own faces first.
        let mut draw_calls = 0;
        if let Some(tier) = self.enhanced.as_mut().filter(|_| enhanced) {
            draw_calls +=
                tier.prepare_menu(&self.device, &mut encoder, &draws, self.counter.as_ref());
        }
        let lighting = (self.enhanced.as_ref())
            .filter(|_| enhanced)
            .and_then(|tier| tier.menu_lighting(&draws));
        draw_calls += over_pass(
            &mut encoder,
            &draws,
            0,
            view,
            &depth,
            (&self.pipelines, lighting),
            self.counter.as_ref(),
        );
        let measured = timing
            .zip(work)
            .map(|((timer, _, pending), work)| (timer, pending, work));
        if let FinalPass::Upscale(output) = last {
            self.encode_upscale(&mut encoder, output);
            draw_calls += 1;
        }
        self.submit(encoder, measured, !matches!(last, FinalPass::Defer));
        draw_calls
    }
}
