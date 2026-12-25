// Generated from the card store by `just card header`: notes go below the end marker.
//! Ziatora, the Incinerator {3}{B}{R}{G}
//! Legendary Creature — Demon Dragon, 6/6
//!
//! Flying
//! At the beginning of your end step, you may sacrifice another creature. When you do, Ziatora
//! deals damage equal to that creature's power to any target and you create three Treasure tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ZiatoraTheIncinerator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive_carrying(if_you_do(), 1, &Amount::Power(Objects::Sacrificed)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Carried,
                },
                create_tokens(you(), &TREASURE, 3),
            ])),
    ])
    .wordings(&[
        Wording::of(0)
            .says_you()
            .joined(&[Join::Stop, Join::And])
            .refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).says_you().joined(&[Join::Stop, Join::And]),
    ])
    .card()
    .creating(&[&TREASURE]);
