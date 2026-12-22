//! Draw records for the ground plane.

use glam::{Affine3A, Vec2};

use super::{Draw, Material, Mesh, TextureArray};

impl Draw {
    /// A solid shape of the table material, drawn in its tint. It reads no `uv` or `layer`, and
    /// `params` is zero.
    #[must_use]
    pub fn table(transform: Affine3A, tint: [u8; 4]) -> Self {
        Self::new(
            transform,
            tint,
            Material::Table,
            TextureArray::SmallFaces,
            Mesh::Card,
        )
    }

    /// Marks the plane of the glass cover. The renderer draws the table mesh
    /// here and skips the marker when drawing ordinary solid shapes.
    #[must_use]
    pub fn tabletop(transform: Affine3A, tint: [u8; 4]) -> Self {
        let mut draw = Self::table(transform, tint);
        draw.params = [0.0, 0.0, -1.0, 0.0];
        draw
    }

    /// Marks the plane of the glass cover, and asks for the clockwork under it to arrange a
    /// vertical cradle column beneath `cradle` (a point on the screen in normalized device
    /// coordinates), spanning vertically up to `column_top` (the column's outer edge in
    /// normalized device `y`).
    #[must_use]
    pub fn cradled_tabletop(
        transform: Affine3A,
        tint: [u8; 4],
        cradle: Vec2,
        column_top: f32,
    ) -> Self {
        let mut draw = Self::tabletop(transform, tint);
        draw.params = [
            cradle.x,
            cradle.y,
            -1.0,
            (column_top - cradle.y).max(0.01),
        ];
        draw
    }

    /// The point on the screen a tabletop record from `cradled_tabletop` holds a cradle under,
    /// or `None` for a plain tabletop.
    #[must_use]
    pub fn cradle(&self) -> Option<Vec2> {
        (self.is_tabletop() && self.params[3] > 0.0)
            .then(|| Vec2::new(self.params[0], self.params[1]))
    }

    /// The vertical distance in normalized device coordinates from the cradle's centre to the
    /// column's outer edge, or `None` for a plain tabletop.
    #[must_use]
    pub fn cradle_span(&self) -> Option<f32> {
        (self.is_tabletop() && self.params[3] > 0.0).then_some(self.params[3])
    }

    /// Whether this record locates the table surface.
    #[must_use]
    pub fn is_tabletop(&self) -> bool {
        self.material == Material::Table as u8 && self.params[2] < 0.
    }
}
