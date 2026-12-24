// Generated from the card store by `just card header`: notes go below the end marker.
//! Dune Drifter {X}{W}{B}
//! Artifact — Vehicle, 3/3
//!
//! When this Vehicle enters, return target artifact or creature card with mana value X or less from
//! your graveyard to the battlefield.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuneDrifter
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Filter::Whose(&Players::You),
                mana_value_at_most_x(),
            ])))
            .effect(&return_to_battlefield(target())),
        Ability::crew(2),
    ])
    .card();
