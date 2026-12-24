// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovinize {1}{U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and has base power and toughness 0/1.
// End of the generated card header.
// Provisional (unread d375490b360e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ovinize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
