// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlikely Alliance {1}{W}
//! Enchantment
//!
//! {1}{W}: Target nonattacking, nonblocking creature gets +0/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlikelyAlliance
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Attacking),
            Filter::Not(&Filter::Blocking),
        ])))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
