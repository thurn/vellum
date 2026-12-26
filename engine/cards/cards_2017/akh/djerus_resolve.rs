// Generated from the card store by `just card header`: notes go below the end marker.
//! Djeru's Resolve {W}
//! Instant
//!
//! Untap target creature. Prevent all damage that would be dealt to it this turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjerusResolve
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Untap(target()),
                prevent_all_damage(target()),
            ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();
