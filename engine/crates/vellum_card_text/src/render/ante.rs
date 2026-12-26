//! One template per [`AnteEffect`]: the instructions of a game played for ante.

use super::Ctx;
use crate::effect::{AnteEffect, Objects, Players};

impl Ctx {
    /// "Each player antes the top card of their library", "ante this artifact", and "put all other
    /// cards you own from the ante into your graveyard".
    pub(super) fn ante_effect(&mut self, effect: &AnteEffect) -> String {
        match *effect {
            AnteEffect::Ante(objects) => {
                let Objects::LibraryTop { players, .. } = objects else {
                    return self.acts(("ante", "antes"), objects, "");
                };
                let clause = self.clause(*players, ("ante", "antes"), |c| c.objects(objects));
                self.plural = self.is_plural(objects);
                clause
            }
            AnteEffect::ReturnFromAnte { .. } => self.clause(Players::You, ("put", "puts"), |_| {
                "all other cards you own from the ante into your graveyard".to_owned()
            }),
        }
    }
}
