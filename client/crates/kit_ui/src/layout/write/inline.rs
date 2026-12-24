//! The atlas icons that stand in a line of text, such as a card's pawprint.

use glam::Vec2;
use kit_base::geometry::{Rect, plane::ScreenPlane};
use kit_frame::frame::text::faded;
use kit_frame::frame::{Band, Draw, FrameBuilder, Missing};
use kit_text::text::Block;

use super::super::Layer;
use super::Look;
use crate::widgets::icons::atlas_size;

impl Layer {
    /// Draws each symbol of `block` that is an atlas icon over its box in the line, in the color
    /// of the span it stands in, or in `tint`, the text's own. One the atlas holds no cell for
    /// draws nothing, and is noted against the resolved element at `index`.
    pub(super) fn write_inline_icons(
        &self,
        block: &Block,
        (origin, tint): (Vec2, [u8; 4]),
        index: u32,
        look: &Look<'_>,
        builder: &mut FrameBuilder,
        camera: &ScreenPlane,
    ) {
        let clip = look.clip.map_or(0, |(_, entry)| entry);
        for symbol in &block.symbols {
            let Some((icon, color)) = symbol.art else {
                continue;
            };
            let size = atlas_size(icon);
            let Some(sprite) = self.icons.get(icon, size) else {
                builder.undrawn(index, Missing::Icon { icon: icon.0, size });
                continue;
            };
            let at = Rect {
                x: origin.x + symbol.rect.x,
                y: origin.y + symbol.rect.y,
                ..symbol.rect
            };
            let ink = color.map_or(tint, |color| faded(look.filters.color(color), look.opacity));
            let draw = Draw::icon(camera.layer_transform(at), ink, sprite);
            let draw = if clip > 0 { draw.with_clip(clip) } else { draw };
            builder.draw(Band::Layer, draw);
        }
    }
}
