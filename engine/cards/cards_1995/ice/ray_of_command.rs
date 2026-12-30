// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Command {3}{U}
//! Instant
//!
//! Untap target creature an opponent controls and gain control of it until end of turn. That
//! creature gains haste until end of turn. When you lose control of the creature, tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfCommand
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::control_changes(
                vellum_card::Subject::Carried(Filter::Any),
                Players::EachPlayer,
                Players::You,
            )
            .next(),
        )
        .effect(&Effect::Tap(carried_object())),
    ])
    .card();
