//! The words for who or what a prevention shield is on.

use super::{Ctx, Kind};
use crate::continuous::ChosenKind;
use crate::effect::{Objects, Players, Prevention, Recipients};
use crate::filter::Filter;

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
            // One shield that damage to any of them uses up: "to you and/or permanents you control".
            (Prevention::Next(_) | Prevention::NextAmount(_), _) if to.is_you_and_yours() => {
                "you and/or permanents you control".to_owned()
            }
            _ => self.recipients(to),
        }
    }

    /// The sources a shield is against: "red sources", or "sources of the color of your choice"
    /// where no instruction before chose the color.
    pub(super) fn shielded_from(&mut self, from: Filter) -> String {
        if from == Filter::Chosen(ChosenKind::Color) && self.chose != Some(ChosenKind::Color) {
            return "sources of the color of your choice".to_owned();
        }
        self.noun(from, Kind::Source).plural(Kind::Source)
    }
}
