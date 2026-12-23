// Generated from the card store by `just card header`: notes go below the end marker.
//! Subway Train {2}
//! Artifact — Vehicle, 3/1
//!
//! When this Vehicle enters, you may pay {G}. If you do, search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubwayTrain
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{G}")),
            if_then(
                if_you_do(),
                &search(
                    you(),
                    Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
                    Found::RevealToHand,
                ),
            ),
        ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
