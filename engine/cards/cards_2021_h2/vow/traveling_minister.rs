// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveling Minister {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Target creature gets +1/+0 until end of turn. You gain 1 life. Activate only as a sorcery.
// End of the generated card header.
// Phase draft dc9d126d50b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelingMinister
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 1),
        ]))])
    .card();
