// Generated from the card store by `just card header`: notes go below the end marker.
//! Brigone, Soldier of Meletis {1}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Vigilance
//! Heroic — Whenever you cast a spell that targets Brigone, put a +1/+1 counter on Brigone.
//! {T}, Remove a +1/+1 counter from Brigone: Draw a card.
// End of the generated card header.
// Provisional (unread e7883dfbfbf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrigoneSoldierOfMeletis
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::PlusOne),
        ]))
        .effect(&draw(you(), 1)),
    ])
    .card();
