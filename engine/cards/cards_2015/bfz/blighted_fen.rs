// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Fen
//! Land
//!
//! {T}: Add {C}.
//! {4}{B}, {T}, Sacrifice this land: Target opponent sacrifices a creature of their choice.
// End of the generated card header.
// Phase draft 6f9c8e623979: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedFen
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::opponent())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .card();
