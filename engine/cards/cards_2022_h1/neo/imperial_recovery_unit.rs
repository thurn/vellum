// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Recovery Unit {2}{W}
//! Artifact — Vehicle, 3/4
//!
//! Whenever this Vehicle attacks, return target creature or Vehicle card with mana value 2 or less
//! from your graveyard to your hand.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialRecoveryUnit
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(2),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(2),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
