//! The cards that views named before the client was given their records. The table draws such a
//! card as the card back, which looks like an ordinary hidden card, so the client lists each
//! name for its host. The app journals it, and the autoplayer fails a run on it. A host
//! must give the client the records of a view's names (`Input::Cards`) before the view; every
//! path that feeds views does, the local game, a prepared game, a replay and a guest's game.

use std::collections::BTreeSet;

use game_table::faces::FaceList;
use vellum_protocol::protocol::PlayerView;

use super::Client;

/// The names reported since the face list was last replaced, and those the host has not
/// taken yet.
#[derive(Default)]
pub(super) struct Faceless {
    reported: BTreeSet<String>,
    waiting: Vec<String>,
}

impl Faceless {
    /// Forgets which names were reported, because a new face list replaced the old one.
    pub(super) fn replaced(&mut self) {
        self.reported.clear();
    }

    /// Lists each name in `view` that `list` has no face for and that was not listed yet.
    /// Allocates only for such a name.
    pub(super) fn note(&mut self, list: &FaceList, view: &PlayerView) {
        for name in list.faceless(view) {
            if !self.reported.contains(name) {
                self.reported.insert(name.to_owned());
                self.waiting.push(name.to_owned());
            }
        }
    }
}

impl Client {
    /// The card names that views have named since the last call without a record in the
    /// client's face list, each once per face list. The client draws those cards as the card
    /// back. A host journals them as an error, and a test fails on them.
    pub fn take_faceless(&mut self) -> Vec<String> {
        std::mem::take(&mut self.features.faceless.waiting)
    }
}
