// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Jet {1}{R}
//! Sorcery
//!
//! Flame Jet deals 3 damage to target player or planeswalker.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 87924f52aa40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
