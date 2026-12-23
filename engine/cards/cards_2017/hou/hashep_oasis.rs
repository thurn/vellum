// Generated from the card store by `just card header`: notes go below the end marker.
//! Hashep Oasis
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add {G}.
//! {1}{G}{G}, {T}, Sacrifice a Desert: Target creature gets +3/+3 until end of turn. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft 811ce62acd0b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HashepOasis
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Green),
        ),
        Ability::activated(Cost::of(
            mana("{1}{G}{G}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
