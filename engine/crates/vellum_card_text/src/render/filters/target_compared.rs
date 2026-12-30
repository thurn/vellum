//! Targets chosen by another player or compared with a player, whose words come before the
//! instructions that use them.

use super::super::Ctx;
use super::{Filter, Kind, TargetSpec, Zone};
use crate::effect::{Amount, Condition, Players};
use crate::{CarriedChoice, Comparison, Objects, OpponentsChoice};

impl Ctx {
    /// "You choose target creature an opponent controls, and that opponent chooses target
    /// creature" ([`TargetSpec::chosen_by_controller_of_first`]) or "Choose target opponent who
    /// ... as you activate this ability" ([`TargetSpec::only_as_chosen`]), where the targets of
    /// the ability ask for it. The instructions then refer back to them.
    pub(super) fn chosen_first(&mut self) -> Option<String> {
        match self.targets[..] {
            [first, second]
                if second.chosen_by_opponent == Some(OpponentsChoice::ControllerOfFirst) =>
            {
                let yours = self.target_phrase(first);
                let theirs = self.target_phrase(TargetSpec {
                    chosen_by_opponent: None,
                    ..second
                });
                self.mentioned[0] = true;
                self.mentioned[1] = true;
                Some(format!(
                    "you choose {yours}, and that opponent chooses {theirs}"
                ))
            }
            [first, ..] => {
                let condition = first.only_as_chosen?;
                let who = self.fewer_cards(condition)?;
                let player = self.target_phrase(first);
                self.mentioned[0] = true;
                Some(format!(
                    "choose {player} who has {who} than you do as you activate this ability"
                ))
            }
            [] => None,
        }
    }

    /// "At least two fewer creature cards in their graveyard".
    fn fewer_cards(&mut self, condition: &Condition) -> Option<String> {
        let &Condition::Compare(
            Amount::Plus(n, &Amount::Count(&theirs)),
            Comparison::AtMost,
            Amount::Count(_),
        ) = condition
        else {
            return None;
        };
        let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::ThatPlayer,
            filter,
        } = theirs
        else {
            return None;
        };
        let card = Kind::Card(None);
        let cards = self.noun(filter, card).plural(card);
        Some(format!(
            "at least {} fewer {cards} in their graveyard",
            super::super::words::number(u8::try_from(n).ok()?)
        ))
    }

    /// "That player chooses target player who controls more lands than they do and is their
    /// opponent" ([`CarriedChoice::OpponentsControllingMore`],
    /// [`CarriedChoice::OpponentsWithMore`]).
    pub(in crate::render) fn their_opponent_chosen(
        &mut self,
        targets: &[TargetSpec],
    ) -> Option<String> {
        let has =
            targets
                .iter()
                .find_map(|spec| match spec.chosen_by_carried {
                    Some(CarriedChoice::OpponentsControllingMore(types)) => {
                        Some(self.controls_more(Filter::Types(types)))
                    }
                    Some(CarriedChoice::OpponentsWithMore(&Amount::Count(
                        &Objects::InZoneOf { zone, filter, .. },
                    ))) => match zone {
                        Zone::Battlefield => Some(self.controls_more(filter)),
                        Zone::Hand => Some("has more cards in hand".to_owned()),
                        _ => None,
                    },
                    _ => None,
                })?;
        Some(format!(
            "that player chooses target player who {has} than they do and is their opponent"
        ))
    }

    fn controls_more(&mut self, filter: Filter) -> String {
        let permanent = Kind::Permanent;
        let what = self.noun(filter, permanent).plural(permanent);
        format!("controls more {what}")
    }
}

/// The words for the first or second target once [`Ctx::chosen_first`] has said both.
pub(in crate::render) fn chosen_pronoun(targets: &[TargetSpec], n: usize) -> Option<&'static str> {
    let by_first =
        |spec: &TargetSpec| spec.chosen_by_opponent == Some(OpponentsChoice::ControllerOfFirst);
    if !targets.get(1).is_some_and(by_first) {
        return None;
    }
    ["the creature you chose", "the creature your opponent chose"]
        .get(n)
        .copied()
}
