//! Wording for a comparison that asks what the instruction before did, or how far a life total
//! is above the starting one.

use crate::filter::Filter;
use crate::target::TargetKind;
use crate::{Amount, Comparison, Objects, Players, SpecIx};

use super::super::filters::Kind;
use super::super::words::number;
use super::Ctx;

impl Ctx {
    pub(super) fn compare_this_way(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        if left == crate::Amount::PlayersWho(Players::EachPlayer, &crate::phrases::HOLDS_MOST_CARDS)
            && (comparison, right) == (crate::Comparison::AtLeast, crate::Amount::Fixed(1))
        {
            return Some("a player has more cards in hand than each other player".to_owned());
        }
        if left == crate::Amount::PlayersWho(Players::EachPlayer, &crate::phrases::HOLDS_MOST_LIFE)
            && (comparison, right) == (crate::Comparison::AtLeast, crate::Amount::Fixed(1))
        {
            return Some("a player has more life than each other player".to_owned());
        }
        if comparison != Comparison::AtLeast {
            return None;
        }
        match (left, right) {
            // "If an artifact is destroyed this way", of the one permanent an instruction
            // targeted to destroy.
            (Amount::DestroyedThisWay, Amount::Fixed(1)) if self.destroyed_target.is_some() => self
                .destroyed_target
                .as_ref()
                .map(|target| format!("{target} is destroyed this way")),
            // "If you draw one or more cards this way".
            (Amount::ThatMany, Amount::Fixed(n)) if self.drew_this_way => {
                let n = number(n);
                Some(format!("you draw {n} or more cards this way"))
            }
            // "If a land card is milled this way": asked of the milled cards themselves, so
            // that it still holds after another instruction.
            (Amount::Count(&Objects::Matching(&Objects::Milled, filter)), Amount::Fixed(1)) => {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                Some(format!("{card} is milled this way"))
            }
            // "If an instant or sorcery card was milled this way", of the cards just milled.
            (Amount::Count(&Objects::Matching(&Objects::Those, filter)), Amount::Fixed(1))
                if self.done_this_way == Some("milled") =>
            {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                Some(format!("{card} was milled this way"))
            }
            (Amount::OTHER_SPELLS_CAST, Amount::Fixed(1)) => {
                Some("you've cast another spell this turn".to_owned())
            }
            // "If you sacrificed a permanent this way".
            (Amount::ThoseOf(Players::You), Amount::Fixed(1)) if self.sacrificed.is_some() => {
                Some("you sacrificed a permanent this way".to_owned())
            }
            // "If you return four or more nontoken permanents you control this way".
            (
                Amount::Count(&Objects::ExceptThoseOf(
                    &Objects::Matching(&Objects::Those, Filter::Not(&Filter::Token)),
                    &Players::EachOpponent,
                )),
                Amount::Fixed(n),
            ) => {
                let n = number(n);
                Some(format!(
                    "you return {n} or more nontoken permanents you control this way"
                ))
            }
            // "If at least one creature card was exiled this way".
            (Amount::Count(&Objects::Matching(&Objects::Those, filter)), Amount::Fixed(1))
                if self.done_this_way == Some("exiled") =>
            {
                let kind = Kind::Card(None);
                // Of the one graveyard card an instruction targeted, "a creature card".
                let one = self.targets.first().is_some_and(|spec| {
                    spec.kind == TargetKind::GraveyardCard
                        && !self.is_plural(Objects::Target(SpecIx::new(0)))
                });
                if one {
                    let card = self.noun(filter, kind).indefinite(kind);
                    Some(format!("{card} was exiled this way"))
                } else {
                    let card = self.noun(filter, kind).singular(kind);
                    Some(format!("at least one {card} was exiled this way"))
                }
            }
            (Amount::Life(Players::You), Amount::NotedLifeTotal(objects)) => Some(format!(
                "your life total is greater than or equal to the last noted life total for {}",
                self.objects(objects)
            )),
            (Amount::Life(Players::You), Amount::StartingLife(Players::You)) => Some(
                "your life total is greater than or equal to your starting life total".to_owned(),
            ),
            // "If you have at least 10 life more than your starting life total".
            (Amount::Life(Players::You), Amount::Plus(n, &Amount::StartingLife(Players::You))) => {
                Some(format!(
                    "you have at least {n} life more than your starting life total"
                ))
            }
            _ => None,
        }
    }
}
