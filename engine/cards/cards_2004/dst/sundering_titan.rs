// Generated from the card store by `just card header`: notes go below the end marker.
//! Sundering Titan {8}
//! Artifact Creature — Golem, 7/10
//!
//! When this creature enters or leaves the battlefield, choose a land of each basic land type, then
//! destroy those lands.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: [Filter; 5] = [
    Filter::Subtype(Subtype::Plains),
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Mountain),
    Filter::Subtype(Subtype::Forest),
];

static DESTROY_LANDS: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::ChooseOneOfEach {
        among: &LANDS,
        prompt: Prompt::new(Purpose::Choose).most(1),
    }),
    destroy(those()),
]);

pub static CARD: CardDef = Printed::SunderingTitan
    .abilities(&[
        when_enters(&DESTROY_LANDS),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&DESTROY_LANDS)
            .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::That(ReferenceNoun::Land))]),
        Wording::of(1)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::That(ReferenceNoun::Land))]),
    ])
    .card();
