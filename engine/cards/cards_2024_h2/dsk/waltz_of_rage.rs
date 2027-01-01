// Generated from the card store by `just card header`: notes go below the end marker.
//! Waltz of Rage {3}{R}{R}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to each other creature. Until end of
//! turn, whenever a creature you control dies, exile the top card of your library. You may play it
//! until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::WaltzOfRage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(permanents(Filter::All(&[
                        creature(),
                        Filter::Not(&Filter::OneOf(&target())),
                    ]))),
                    amount: Amount::Power(target()),
                }),
                grant_trigger(1),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::A(creature_you_control()))
                .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
