// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Dismantler {1}{W}
//! Creature — Human Artificer, 1/4
//!
//! Artifacts your opponents control enter tapped.
//! {X}{X}{W}, Sacrifice this creature: Destroy each artifact with mana value X.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessDismantler
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::activated(Cost::of(mana("{X}{X}{W}"), &[CostPart::SACRIFICE])).effect(&destroy(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                mana_value_is_x(),
            ])),
        )),
    ])
    .card();
