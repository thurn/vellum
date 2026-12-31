//! What a later sentence counts "this way": the cards revealed from a hand or discarded.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Amount, ChoiceEffect, Effect, Objects, Players};
use crate::{Condition, Zone};

/// What [`Amount::ThatMany`] counts after an instruction in this module.
#[derive(Clone, Copy)]
pub(super) enum Counted {
    Revealed,
    Discarded,
}

impl Counted {
    /// "Card revealed this way".
    pub(super) const fn each(self) -> &'static str {
        match self {
            Self::Revealed => "card revealed this way",
            Self::Discarded => "card discarded this way",
        }
    }

    /// "The number of cards revealed this way".
    pub(super) const fn number(self) -> &'static str {
        match self {
            Self::Revealed => "the number of cards revealed this way",
            Self::Discarded => "the number of cards discarded this way",
        }
    }
}

impl Ctx {
    /// "Reveal any number of green cards in your hand. ...", or "Discard X cards, then return
    /// a card from your graveyard to your hand for each card discarded this way." A reveal
    /// that "if you do" follows keeps the wording of an optional one.
    pub(super) fn counted_this_way(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        match effects {
            [
                Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand { filter }),
                rest @ ..,
            ] if !matches!(
                rest,
                []
                    | [
                        Effect::If {
                            condition: Condition::Did,
                            ..
                        },
                        ..
                    ]
            ) =>
            {
                let cards = self.noun(*filter, Kind::Card(None)).plural(Kind::Card(None));
                let mut clauses = vec![format!("reveal any number of {cards} in your hand")];
                self.counted = Some(Counted::Revealed);
                if let Some((returned, rest)) = self.return_for_each(rest, Counted::Revealed) {
                    clauses.push(returned);
                    clauses.extend(self.sequence(rest));
                } else {
                    clauses.extend(self.sequence(rest));
                }
                Some(clauses)
            }
            [
                discard @ Effect::Discard {
                    player: Players::You,
                    count: Amount::X,
                },
                rest @ ..,
            ] => {
                let (returned, rest) = self.return_for_each(rest, Counted::Discarded)?;
                let discard = self.effect(discard).join(". ");
                let mut clauses = vec![format!("{discard}, then {returned}")];
                clauses.extend(self.sequence(rest));
                Some(clauses)
            }
            _ => None,
        }
    }

    /// A choice of one card in your graveyard for each card counted, and their return.
    fn return_for_each<'a>(
        &mut self,
        effects: &'a [Effect],
        counted: Counted,
    ) -> Option<(String, &'a [Effect])> {
        let [
            Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players,
                        filter,
                    },
                count: Amount::ThatMany,
                ..
            },
            Effect::ReturnToHand(Objects::Those),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        if **players != Players::You {
            return None;
        }
        let card = self
            .noun(*filter, Kind::Card(None))
            .indefinite(Kind::Card(None));
        let each = counted.each();
        Some((
            format!("return {card} from your graveyard to your hand for each {each}"),
            rest,
        ))
    }
}
