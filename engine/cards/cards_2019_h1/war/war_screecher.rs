// Generated from the card store by `just card header`: notes go below the end marker.
//! War Screecher {1}{W}
//! Creature — Bird, 1/3
//!
//! Flying
//! {5}{W}, {T}: Other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 82e8d71e54ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarScreecher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{W}"), &[CostPart::TAP])).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
