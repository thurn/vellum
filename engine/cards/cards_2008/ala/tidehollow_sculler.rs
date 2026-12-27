// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidehollow Sculler {W}{B}
//! Artifact Creature — Zombie, 2/2
//!
//! When this creature enters, target opponent reveals their hand and you choose a nonland card from
//! it. Exile that card.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidehollowSculler
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile_linked(those()),
            ])),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .wordings(&[
        Wording::of(0)
            .says_you_at(&[1])
            .joined(&[Join::And, Join::Stop])
            .refers(&[
                (1, Reference::It),
                (2, Reference::That(ReferenceNoun::Card)),
            ]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
