// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Orb {2}
//! Artifact
//!
//! {1}, {T}: If this artifact is on the battlefield, flip it onto the battlefield from a height of
//! at least one foot. If this artifact turns over completely at least once during the flip, destroy
//! all nontoken permanents it touches. Then destroy this artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosOrb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&if_then(
            Condition::OnBattlefield(this()),
            &sequence(&[
                Effect::Throw(&Throw {
                    onto: nontoken(),
                    hit: &[destroy(those())],
                }),
                destroy(this()),
            ]),
        )),
    ])
    .card();
