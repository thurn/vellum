// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron, Artificial Malevolence {3}
//! Legendary Artifact Creature — Robot Villain, 2/4
//!
//! Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a
//! token that's a copy of it. If the token isn't a creature, it becomes a 2/2 Robot Villain
//! creature in addition to its other types.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_ARTIFACT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UltronArtificialMalevolence
    .abilities(&[Ability::triggered(&ANOTHER_ARTIFACT).effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(
            if_you_do(),
            &create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0)),
        ),
    ]))])
    .excepts(&[
        CopyException(&[CopyChange::IfNotCreature(ExceptIx::new(1))]),
        CopyException(&[
            CopyChange::AddCardTypes(Types::CREATURE),
            CopyChange::AddSubtype(Subtype::Robot),
            CopyChange::AddSubtype(Subtype::Villain),
            CopyChange::PowerToughness(2, 2),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
