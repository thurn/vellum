// Generated from the card store by `just card header`: notes go below the end marker.
//! Shielded Aether Thief {1}{U}
//! Creature — Vedalken Rogue, 0/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Whenever this creature blocks, you get {E} (an energy counter).
//! {T}, Pay {E}{E}{E}: Draw a card.
// End of the generated card header.
// Provisional (unread dbf981ae3158, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldedAetherThief
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&add_player_counters(
            you(),
            CounterKind::Energy,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .effect(&draw(you(), 1)),
    ])
    .card();
