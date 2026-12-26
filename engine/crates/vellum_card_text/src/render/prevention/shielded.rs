//! The words for who or what a prevention shield is on.

use super::{Ctx, Kind};
use crate::effect::{Objects, Players, Prevention, Recipients};

impl Ctx {
    /// Who or what a prevention shield is on: "that creature", "players" or "you".
    pub(super) fn shielded(&mut self, to: Recipients, prevention: Prevention) -> String {
        match (prevention, to) {
            (
                Prevention::All | Prevention::AllUntilYourNextTurn,
                Recipients::Permanents(Objects::Target(n)),
            ) if let Some(spec) = self.targets.get(n.index()).copied()
                && !spec.several() =>
            {
                self.target(n)
                    .unwrap_or_else(|| self.noun(spec.filter, Kind::Permanent).that_permanent())
            }
            // "Prevent all combat damage that would be dealt to players this turn."
            (Prevention::All, Recipients::Players(Players::EachPlayer)) => "players".to_owned(),
            _ => self.recipients(to),
        }
    }
}
