// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Cruiser {2}{B}
//! Artifact — Vehicle, 3/2
//!
//! When this Vehicle enters, mill two cards. Then return a creature or Vehicle card from your
//! graveyard to your hand. (To mill two cards, put the top two cards of your library into your
//! graveyard.)
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionCruiser
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 2),
            sequence(&[
                choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Vehicle),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
        Ability::crew(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
