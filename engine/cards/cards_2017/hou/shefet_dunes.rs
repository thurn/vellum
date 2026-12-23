// Generated from the card store by `just card header`: notes go below the end marker.
//! Shefet Dunes
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add {W}.
//! {2}{W}{W}, {T}, Sacrifice a Desert: Creatures you control get +1/+1 until end of turn. Activate
//! only as a sorcery.
// End of the generated card header.
// Phase draft 2d79c853be83: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShefetDunes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::White),
        ),
        Ability::activated(Cost::of(
            mana("{2}{W}{W}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .as_a_sorcery()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
