// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Noble {2}{G}
//! Creature — Faerie Noble, 1/2
//!
//! Flying
//! Other Faerie creatures you control get +0/+1.
//! {T}: Other Faerie creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 12bc2be875ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieNoble
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Faerie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::activated(Cost::TAP).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Faerie),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
