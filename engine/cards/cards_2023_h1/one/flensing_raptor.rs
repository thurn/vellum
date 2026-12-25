// Generated from the card store by `just card header`: notes go below the end marker.
//! Flensing Raptor {2}{W}
//! Creature — Phyrexian Bird, 2/2
//!
//! Flying
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature enters, another target creature you control with toxic gets +1/+1 and gains
//! flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlensingRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::toxic(1),
        when_enters(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))
        .target(
            &TargetSpec::permanent(Filter::All(&[creature(), yours(), Filter::WithToxic])).other(),
        ),
    ])
    .card();
