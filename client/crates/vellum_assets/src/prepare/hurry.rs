//! The scans of the faces on screen download first.
//!
//! With a cold scan cache, every face of a match missed and was queued for download in
//! [`FaceId`] order: the card back, then both decks' cards by name. The download queue fetches
//! one scan at a time at least `vellum_art::INTERVAL` apart, so a card in the opening hand late
//! in the alphabet waited ten seconds or more behind the faces no one could see yet.

use kit_base::atlas::FaceId;

use super::Preparer;

impl Preparer {
    /// Downloads the scans of `faces`, the faces of the cards on screen, before those of every
    /// face not hurried (`vellum_art::ArtCache::hurry`). A face whose scan is cached, or whose
    /// compressed face is, costs no download. Each face of a match is hurried once; the rest
    /// of `faces` is skipped without a lookup, so a host may pass the faces on screen on every
    /// frame. It touches no file and does nothing when no match is being prepared.
    pub fn hurry(&mut self, faces: impl IntoIterator<Item = FaceId>) {
        let Some(game) = self.game.as_ref() else {
            return;
        };
        let (number, hurried) = &mut self.hurried;
        if *number != game.number {
            *number = game.number;
            hurried.clear();
        }
        for face in faces {
            let at = usize::from(face.0);
            if hurried.get(at).copied().unwrap_or(false) {
                continue;
            }
            let Some(listed) = game.faces.get(face) else {
                continue;
            };
            if hurried.len() <= at {
                hurried.resize(at + 1, false);
            }
            hurried[at] = true;
            // A scan path from a card record is always an image's; a failure means only that
            // the cache is dropping.
            let _ = self.shared.art.hurry(&listed.scan);
            if let Some(fallback) = &listed.fallback {
                let _ = self.shared.art.hurry(&fallback.scan);
            }
        }
    }
}
