// Generated from the card store by `just card header`: notes go below the end marker.
//! Action News Crew {1}{W}
//! Creature — Human Citizen, 2/2
//!
//! Vigilance
//! Channel — {6}, Discard this card: Put a +1/+1 counter on each creature you control. Draw a card.
// End of the generated card header.
// Provisional (unread c81185cfefde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActionNewsCrew
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::channel(mana("{6}"))
        .joined(&[vellum_card::Join::Stop])
        .effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            draw(you(), 1),
        ]))])
    .card();
