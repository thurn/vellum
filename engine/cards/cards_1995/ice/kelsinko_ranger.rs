// Generated from the card store by `just card header`: notes go below the end marker.
//! Kelsinko Ranger {W}
//! Creature — Human Ranger, 1/1
//!
//! {1}{W}: Target green creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 45b35122e634, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KelsinkoRanger
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
