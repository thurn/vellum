// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Restless Shadows {4}{B}
//! Creature — Spirit, 3/3
//!
//! When this creature enters, choose one —
//! • Return up to one target Ninja or Rogue creature card from your graveyard to your hand.
//! • Put target creature card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfRestlessShadows
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Ninja),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Rogue),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )],
            ),
            Mode::new(
                &put_into_library(target(), LibraryPosition::Top),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
