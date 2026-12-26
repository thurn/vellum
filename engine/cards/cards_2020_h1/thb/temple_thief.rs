// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple Thief {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! This creature can't be blocked by enchanted creatures or enchantment creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleThief
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Enchanted { ours: false },
            ]),
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::CREATURE),
            ]),
        ])),
    ))])
    .card();
