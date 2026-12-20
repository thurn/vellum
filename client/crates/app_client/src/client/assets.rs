//! Host-facing card face, glyph and icon readiness, and story face routing.

use super::Client;
use app_screens::screens::Screen;
use game_table::faces::{FaceList, Faces};
use kit_ui::input::{AssetReady, FaceSize};

impl Client {
    /// The active scene's faces, which the host's asset workers prepare.
    #[must_use]
    pub fn faces(&self) -> &FaceList {
        self.face_layers().list()
    }

    /// The layer each active face has landed in at each size.
    #[must_use]
    pub fn face_layers(&self) -> &Faces {
        if self.active_story_faces() {
            return self
                .stories
                .board()
                .expect("active story board")
                .face_layers();
        }
        self.show.faces()
    }

    /// Identifies which scene owns the renderer's card face layers.
    #[must_use]
    pub fn face_generation(&self) -> (bool, u64) {
        if self.active_story_faces() {
            (true, self.stories.generation)
        } else {
            (false, self.show.faces().number())
        }
    }

    pub(super) fn active_story_faces(&self) -> bool {
        self.features.screen == Screen::Gallery && self.stories.board().is_some()
    }

    /// How many glyphs the flat layer's text asked for that no atlas page holds yet
    /// (`Glyphs::missing`).
    #[must_use]
    pub fn missing_glyphs(&self) -> usize {
        self.layer.glyphs().missing()
    }

    /// Makes every card's scan arrive late: each board-size face the client holds is forgotten,
    /// and comes back up to `delay` nanoseconds from now (`Faces::hold_scans`).
    pub fn hold_scans(&mut self, delay: u64) {
        self.wake = kit_frame::frame::Wake::Now;
        self.show.faces_mut().hold_scans(self.now, delay);
    }

    /// The host rebuilt the face arrays. Full-size faces need uploading again.
    pub fn face_arrays_made(&mut self) {
        self.wake = kit_frame::frame::Wake::Now;
        if self.active_story_faces() {
            self.stories
                .board_mut()
                .expect("active story board")
                .face_arrays_made();
        } else {
            self.show.faces_mut().low_memory();
        }
    }

    /// Records where the host uploaded each face, glyph or icon the client can draw.
    pub(super) fn asset_ready(&mut self, asset: AssetReady) {
        self.stories.asset(&asset);
        match asset {
            asset @ AssetReady::Face { .. } if self.active_story_faces() => {
                self.stories.give(asset);
            }
            AssetReady::Face { face, size, layer } => {
                let faces = self.show.faces_mut();
                if size == FaceSize::Full || !faces.held(face, self.now) {
                    faces.arrived(face, size, layer);
                }
            }
            AssetReady::Glyphs { page, glyphs } => {
                self.layer.glyphs_mut().add(page, &glyphs);
                self.show.badges_mut().add(page, &glyphs);
            }
            AssetReady::Icons { page, cells } => {
                self.layer.icons_mut().add(page, &cells);
                self.show.badges_mut().add_icons(page, &cells);
            }
        }
    }
}
