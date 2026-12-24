// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Jet {1}{R}
//! Sorcery
//!
//! Flame Jet deals 3 damage to target player or planeswalker.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 87924f52aa40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameJet
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(3)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
