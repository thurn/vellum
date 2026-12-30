// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Mourning {1}{W}
//! Creature — Wall, 0/4
//!
//! Defender
//! When this creature enters, exile a card from the top of your library face down for each opponent
//! you have.
//! Coven — At the beginning of your end step, if you control three or more creatures with different
//! powers, put a card exiled with this creature into its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfMourning
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library_amount(
                &Players::You,
                &Amount::PlayerCount(Players::EachOpponent),
            )),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::DifferentPowers(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&sequence(&[
                choose(
                    you(),
                    exiled_with_this(),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                return_to_hand(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
