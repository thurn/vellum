// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat Centurion {2}{B}
//! Artifact Creature — Phyrexian Warrior, 2/2
//!
//! Sacrifice another artifact or creature: This creature gets +2/+2 until end of turn. Activate
//! only once each turn.
// End of the generated card header.
// Phase draft 6926e4d97124: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutthroatCenturion
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        )]))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
