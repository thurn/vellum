//! Draw records for the ground plane.

use glam::Affine3A;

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

    /// Whether this record locates the table surface.
    #[must_use]
    pub fn is_tabletop(&self) -> bool {
        self.material == Material::Table as u8 && self.params[2] < 0.
    }
}
