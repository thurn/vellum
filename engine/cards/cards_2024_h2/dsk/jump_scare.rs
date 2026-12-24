// Generated from the card store by `just card header`: notes go below the end marker.
//! Jump Scare {W}
//! Instant
//!
//! Until end of turn, target creature gets +2/+2, gains flying, and becomes a Horror enchantment
//! creature in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JumpScare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Horror),
                Modification::AddTypes(Types::ENCHANTMENT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
