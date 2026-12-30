// Generated from the card store by `just card header`: notes go below the end marker.
//! Negan, the Cold-Blooded {2}{R}{W}{B}
//! Legendary Creature — Human Rogue, 4/3
//!
//! When Negan enters, you and target opponent each secretly choose a creature that player controls.
//! Then those choices are revealed, and that player sacrifices those creatures.
//! Whenever an opponent sacrifices a creature, you create a Treasure token.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::NeganTheColdBlooded
    .abilities(&[
        when_enters(&sequence(&[
            Effect::secret_selections(
                you_and_target_player(),
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            ),
            sacrifice(those()),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachOpponent,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card()
    .creating(&[&TREASURE]);
