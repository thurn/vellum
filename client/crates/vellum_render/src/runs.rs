//! How a frame's draw list is cut into draw calls (docs/vellum-3d.md, "The frame": few draw
//! calls). Consecutive records that share a pass, a mesh, a texture array and a clip are one
//! instanced draw call, whatever their materials.

use std::ops::Range;

use kit_frame::frame::{Band, Draw, Frame, Material};

/// The pipeline a record is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    /// `draws[..opaque]`: no blending, writing the depth buffer.
    Opaque,
    /// `draws[opaque..moving_opaque]`: blended, tested against the depth buffer, not writing it.
    Table,
    /// Fully opaque moving cards, drawn over the resting table.
    MovingOpaque,
    /// `draws[moving..layer]`: blended and shaken, tested against moving opaque cards.
    Moving,
    /// `draws[layer..]`: the flat layer, blended with no depth test and not shaken.
    Layer,
    /// Opaque faces in the flat layer's paint order, with blending and depth testing disabled.
    LayerOpaque,
}

impl Pass {
    pub(crate) const fn is_layer(self) -> bool {
        matches!(self, Self::Layer | Self::LayerOpaque)
    }
}

/// One instanced draw call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub pass: Pass,
    /// A `Mesh` value.
    pub mesh: u8,
    /// A `TextureArray` value.
    pub array: u8,
    /// An entry of `Frame::clips` in any pass, or 0 for the whole target.
    pub clip: u8,
    /// Whether this run uses the dedicated Enhanced VFX pipeline.
    pub vfx: bool,
    /// Whether this run uses the Enhanced lit pipeline (`TABLE` or `CARD`).
    pub lit: bool,
    /// The records drawn, as a range of `Frame::draws`.
    pub records: Range<u32>,
    /// The position in paint order of a run that reuses opaque card instances for their edges.
    pub edge_at: Option<u32>,
}

/// The draw calls of `frame`, in drawing order.
pub fn runs(frame: &Frame) -> Runs<'_> {
    runs_in(frame, 0..frame.draws.len() as u32)
}

/// Menu faces alternate with spans of ordinary records. Starting each span at the first
/// record of the frame made a menu with many controls scan the same text over and over.
pub(crate) fn runs_in(frame: &Frame, range: Range<u32>) -> Runs<'_> {
    let total = frame.draws.len() as u32;
    let opaque = frame.opaque.min(total);
    let mut edge_cursor = 0;
    // Only the scene starting at zero draws the shared edges. They may follow its
    // last ordinary record, at the end of the requested range.
    let edges = if range.start == 0 && frame.bands[Band::TableMarks as usize] <= range.end {
        frame.next_table_edge_run(&mut edge_cursor)
    } else {
        None
    };
    Runs {
        frame,
        next: range.start,
        end: range.end.min(total),
        opaque,
        moving_opaque: frame.bands[Band::MovingOpaque as usize].clamp(opaque, total),
        moving: frame.bands[Band::Moving as usize].clamp(opaque, total),
        layer: frame.layer.clamp(opaque, total),
        edge_at: frame.bands[Band::TableMarks as usize],
        edge_cursor,
        edges,
    }
}

/// The iterator `runs` returns. It allocates nothing.
pub struct Runs<'a> {
    frame: &'a Frame,
    next: u32,
    end: u32,
    opaque: u32,
    moving_opaque: u32,
    moving: u32,
    layer: u32,
    edge_at: u32,
    edge_cursor: u32,
    edges: Option<Range<u32>>,
}

impl Runs<'_> {
    fn pass(&self, index: u32) -> Pass {
        if index < self.opaque {
            Pass::Opaque
        } else if index < self.moving_opaque {
            Pass::Table
        } else if index < self.moving {
            Pass::MovingOpaque
        } else if index < self.layer {
            Pass::Moving
        } else if self.frame.opaque_layer_card(index as usize) {
            Pass::LayerOpaque
        } else {
            Pass::Layer
        }
    }
}

/// Whether `draw` uses lighting and shadows in the Enhanced main pass.
const fn is_lit(draw: &Draw) -> bool {
    draw.material == Material::Table as u8 || draw.material == Material::Card as u8
}

impl Iterator for Runs<'_> {
    type Item = Run;

    fn next(&mut self) -> Option<Run> {
        let draws = &self.frame.draws[..self.end as usize];
        let start = self.next;
        if start == self.edge_at
            && let Some(records) = self.edges.take()
        {
            let first = &draws[records.start as usize];
            self.edges = self.frame.next_table_edge_run(&mut self.edge_cursor);
            return Some(Run {
                pass: Pass::Table,
                mesh: first.mesh() as u8,
                array: first.texture_array() as u8,
                clip: first.clip(),
                vfx: false,
                lit: is_lit(first),
                records,
                edge_at: Some(start),
            });
        }
        let first = draws.get(start as usize)?;
        let pass = self.pass(start);
        let vfx = first.is_vfx();
        let lit = is_lit(first);
        let mut end = start + 1;
        while let Some(draw) = draws.get(end as usize) {
            if (end == self.edge_at && self.edges.is_some())
                || draw.flags != first.flags
                || draw.is_vfx() != vfx
                || is_lit(draw) != lit
                || self.pass(end) != pass
            {
                break;
            }
            end += 1;
        }
        self.next = end;
        Some(Run {
            pass,
            mesh: first.mesh() as u8,
            array: first.texture_array() as u8,
            clip: first.clip(),
            vfx,
            lit,
            records: start..end,
            edge_at: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use glam::Affine3A;
    use kit_base::atlas::{FaceSize, Tier};
    use kit_frame::frame::{Draw, FrameBuilder, Sprite};

    use super::*;

    fn card() -> Draw {
        Draw::card(
            Affine3A::IDENTITY,
            [255; 4],
            FaceSize::Board,
            1,
            0,
            0.0,
            0.0,
        )
    }

    #[test]
    fn records_split_by_pass_mesh_array_and_clip() {
        let mut frame = Frame::with_capacity(0, 16, 0);
        let mut builder =
            FrameBuilder::new(&mut frame, Tier::Baseline, glam::Vec2::new(63.0, 88.0));
        builder.draw(Band::Opaque, card());
        builder.draw(
            Band::Opaque,
            Draw::table(Affine3A::IDENTITY, [0, 0, 0, 255]),
        );
        let shadow = Draw::contact_shadow(Affine3A::IDENTITY, [0, 0, 0, 128], 2.0);
        builder.draw(Band::ContactShadows, shadow);
        builder.draw(Band::ContactShadows, shadow);
        builder.draw(Band::TableMarks, card().edge());
        let glow = Draw::glow(Affine3A::IDENTITY, [255; 4], Sprite::default(), 0.5);
        builder.draw(Band::Glows, glow);
        builder.draw(Band::Layer, glow);
        builder.draw(Band::Layer, glow.with_clip(1));
        let frame = builder.finish();
        let found: Vec<(Pass, Range<u32>)> =
            runs(frame).map(|run| (run.pass, run.records)).collect();
        assert_eq!(
            found,
            [
                (Pass::Opaque, 0..2),
                (Pass::Table, 2..4),
                (Pass::Table, 4..5),
                (Pass::Table, 5..6),
                (Pass::Layer, 6..7),
                (Pass::Layer, 7..8),
            ]
        );
    }

    #[test]
    fn vfx_records_split_into_their_own_runs_and_batch_together() {
        use kit_frame::frame::Vfx;

        let mut frame = Frame::with_capacity(0, 8, 0);
        let mut builder =
            FrameBuilder::new(&mut frame, Tier::Enhanced, glam::Vec2::new(63.0, 88.0));
        let glow = Draw::glow(Affine3A::IDENTITY, [255; 4], Sprite::default(), 0.0);
        let chevron = Draw::vfx(Affine3A::IDENTITY, [255; 4], Vfx::Chevron, [0.0; 4]);
        let shield = Draw::vfx(Affine3A::IDENTITY, [255; 4], Vfx::ShieldDome, [0.0; 4]);
        builder.draw(Band::Glows, glow);
        builder.draw(Band::Glows, chevron);
        builder.draw(Band::Glows, shield);
        let frame = builder.finish();
        let found: Vec<(Pass, bool, Range<u32>)> = runs(frame)
            .map(|run| (run.pass, run.vfx, run.records))
            .collect();
        assert_eq!(
            found,
            [(Pass::Table, false, 0..1), (Pass::Table, true, 1..3)]
        );
        assert_eq!(frame.load.draw_calls, 2);
    }

    #[test]
    fn lit_and_unlit_records_split_into_separate_runs_in_order() {
        let mut frame = Frame::with_capacity(0, 8, 0);
        let mut builder =
            FrameBuilder::new(&mut frame, Tier::Enhanced, glam::Vec2::new(63.0, 88.0));
        let table = Draw::table(Affine3A::IDENTITY, [0, 0, 0, 128]);
        let card = card();
        let shadow = Draw::contact_shadow(Affine3A::IDENTITY, [0, 0, 0, 128], 2.0);
        let glow = Draw::glow(Affine3A::IDENTITY, [255; 4], Sprite::default(), 0.5);
        let particle = Draw::particle(Affine3A::IDENTITY, [255; 4], Sprite::default(), 0.25, 0.5);
        builder.draw(Band::Opaque, card);
        builder.draw(Band::Opaque, table);
        builder.draw(Band::ContactShadows, shadow);
        builder.draw(Band::Glows, glow);
        builder.draw(Band::Particles, particle);
        let frame = builder.finish();
        let found: Vec<(Pass, bool, Range<u32>)> = runs(frame)
            .map(|run| (run.pass, run.lit, run.records))
            .collect();
        assert_eq!(
            found,
            [
                (Pass::Opaque, true, 0..2),
                (Pass::Table, false, 2..3),
                (Pass::Table, false, 3..5),
            ]
        );
    }

    #[test]
    fn lit_and_unlit_records_split_even_with_matching_flags() {
        let mut frame = Frame::with_capacity(0, 4, 0);
        let mut table = Draw::table(Affine3A::IDENTITY, [0, 0, 0, 128]);
        let shadow = Draw::contact_shadow(Affine3A::IDENTITY, [0, 0, 0, 128], 2.0);
        table.flags = shadow.flags;
        frame.draws = vec![table, shadow, table];
        frame.opaque = 0;
        frame.bands = [0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3];
        frame.layer = 3;
        let found: Vec<(bool, Range<u32>)> =
            runs(&frame).map(|run| (run.lit, run.records)).collect();
        assert_eq!(found, [(true, 0..1), (false, 1..2), (true, 2..3)]);
    }
}
