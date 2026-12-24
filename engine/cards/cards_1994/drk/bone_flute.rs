// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Flute {3}
//! Artifact
//!
//! {2}, {T}: All creatures get -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread cd6d9a37fa3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneFlute
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
