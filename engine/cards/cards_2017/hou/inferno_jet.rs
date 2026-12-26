// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Jet {5}{R}
//! Sorcery
//!
//! Inferno Jet deals 6 damage to target opponent or planeswalker.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 499acdf60f85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoJet
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(6)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
