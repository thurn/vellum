// Generated from the card store by `just card header`: notes go below the end marker.
//! Wedding Ring {2}{W}{W}
//! Artifact
//!
//! When this artifact enters, if it was cast, target opponent creates a token that's a copy of it.
//! Whenever an opponent who controls an artifact named Wedding Ring draws a card during their turn,
//! you draw a card.
//! Whenever an opponent who controls an artifact named Wedding Ring gains life during their turn,
//! you gain that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent who controls an artifact named Wedding Ring ... during their turn": part of the
/// event, so it need not still hold as the ability resolves.
const RINGED_ON_THEIR_TURN: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::ThatPlayer,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Named("Wedding Ring"),
            ]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::TurnOf(Players::ThatPlayer),
]);

pub static CARD: CardDef = Printed::WeddingRing
    .abilities(&[
        when_enters(&create_copy(target_player(), this()))
            .target(&TargetSpec::opponent())
            .only_if(&Condition::WasCast(Objects::This)),
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .triggers_while(&RINGED_ON_THEIR_TURN)
            .effect(&draw(you(), 1)),
        Ability::triggered(&const { Trigger::gains_life(Players::EachOpponent) })
            .triggers_while(&RINGED_ON_THEIR_TURN)
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            }),
    ])
    .card();
