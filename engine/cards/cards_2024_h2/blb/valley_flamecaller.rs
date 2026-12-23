// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Flamecaller {2}{R}
//! Creature — Lizard Warlock, 3/3
//!
//! If a Lizard, Mouse, Otter, or Raccoon you control would deal damage to a permanent or player, it
//! deals that much damage plus 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ValleyFlamecaller
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: Filter::All(&[
                yours(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Lizard),
                    Filter::Subtype(Subtype::Mouse),
                    Filter::Subtype(Subtype::Otter),
                    Filter::Subtype(Subtype::Raccoon),
                ]),
            ]),
            to: None,
            combat: None,
        },
        1,
    ))])
    .card();
