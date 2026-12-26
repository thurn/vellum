// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Harmony {G}{W}
//! Instant
//!
//! Whenever a creature or enchantment you control enters this turn, draw a card.
//! Flashback {2}{G}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::RiteOfHarmony
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
                    yours(),
                ])),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}{W}"),
        parts: &[],
    }])
    .card();
