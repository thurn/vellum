// Generated from the card store by `just card header`: notes go below the end marker.
//! Brine Shaman {1}{B}
//! Creature — Human Cleric Shaman, 1/1
//!
//! {T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn.
//! {1}{U}{U}, Sacrifice a creature: Counter target creature spell.
// End of the generated card header.
// Phase draft cefeb6d19312: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrineShaman
    .abilities(&[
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
        Ability::activated(Cost::of(
            mana("{1}{U}{U}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target())),
    ])
    .card();
