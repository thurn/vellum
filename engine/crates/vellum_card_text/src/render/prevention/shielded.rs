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
                Prevention::All
                | Prevention::AllUntilYourNextTurn
                | Prevention::AllWhileSourceRemains,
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
            // "To you and/or creatures you control".
            (
                Prevention::NextTimeThen(_),
                Recipients::Both(Players::You, Objects::All { filter, .. }),
            ) => {
                let yours = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("you and/or {yours}")
            }
            // "Dealt to creatures you control": those a player controls go without "all".
            (
                Prevention::All,
                Recipients::Permanents(Objects::All {
                    filter: Filter::All(parts),
                    ..
                }),
            ) if parts.contains(&Filter::Whose(&Players::You)) => {
                let said = self.recipients(to);
                said.strip_prefix("all ").unwrap_or(&said).to_owned()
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

    /// "prevent the next N damage that would be dealt this turn to any number of targets, divided
    /// as you choose".
    pub(super) fn divided_prevention(
        &mut self,
        spec: crate::SpecIx,
        total: crate::effect::DividedTotal,
        combat_only: bool,
    ) -> String {
        let damage = if combat_only {
            "combat damage"
        } else {
            "damage"
        };
        let amount = match total {
            crate::effect::DividedTotal::Fixed(n) => format!("{n}"),
            crate::effect::DividedTotal::X | crate::effect::DividedTotal::Carried => "X".to_owned(),
            crate::effect::DividedTotal::Of(of) | crate::effect::DividedTotal::UpTo(of) => {
                // A source that was sacrificed for this has the counters it had, so no time is
                // said: "where X is the number of verse counters on this enchantment".
                if let crate::Amount::Counters(crate::Objects::This, _) = of {
                    self.x_is = Some(self.amount(*of));
                } else {
                    self.announce_x(*of);
                }
                "X".to_owned()
            }
        };
        let recipients = self.divided_recipients(spec, total);
        format!(
            "prevent the next {amount} {damage} that would be dealt this turn to {recipients}, divided as you choose"
        )
    }
}
