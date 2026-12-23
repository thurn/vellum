// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Shaman {1}{B}
//! Creature — Human Cleric Shaman, 1/1
//!
//! {T}, Sacrifice a Swamp: Target creature gets +1/+1 until end of turn.
//! {T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft c188bde83ac3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedShaman
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Swamp)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
