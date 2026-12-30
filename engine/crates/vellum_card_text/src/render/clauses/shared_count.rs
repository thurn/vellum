//! Instructions that one Oracle sentence says of the same count, and an arrival whose
//! reflexive ability names what arrived.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Each player loses life and discards cards equal to the number of permanents they control
    /// but don't own", after the instructions before it.
    pub(super) fn lose_and_discard_alike(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::ForEachPlayer {
                players: Players::EachPlayer,
                starting_with_you: false,
                effect:
                    Effect::LoseLife {
                        player: Players::ThatPlayer,
                        amount,
                    },
            },
            Effect::Discard {
                player: Players::EachPlayer,
                count,
            },
        ] = effects
        else {
            return None;
        };
        let theirs = matches!(
            *amount,
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: Players::ThatPlayer,
                filter: Filter::Not(Filter::OwnedByController),
            })
        );
        if !theirs || amount != count {
            return None;
        }
        let mut clauses = self.sequence(before);
        clauses.push(
            "then each player loses life and discards cards equal to the number of permanents \
             they control but don't own"
                .to_owned(),
        );
        Some(clauses)
    }

    /// "When you put a creature card onto the battlefield this way, it fights ...": the
    /// reflexive ability of a card just put there attacking.
    pub(super) fn arrival_then_reflexive(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let (
            Some(Effect::If {
                then: Effect::PutOntoBattlefield(onto),
                ..
            }),
            &Effect::Reflexive {
                condition: Some(Condition::Is(Objects::Those, filter)),
                object: Some(Objects::Those),
                ability,
                ..
            },
        ) = (previous, effect)
        else {
            return None;
        };
        onto.attacking?;
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        let lead = format!("you put {card} onto the battlefield this way");
        Some(self.reflexive_led(&lead, ability, false))
    }
}
