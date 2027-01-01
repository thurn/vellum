// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbond {2}{R}
//! Instant
//!
//! Choose target creature. Whenever that creature is dealt damage this turn, it deals that much
//! damage to each other creature and each player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Arcbond
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Keyword(&KeywordEffect::RepeatDamageWatch(
                target(),
                1,
            ))),
        Ability::triggered(
            &Trigger::is_dealt_damage(vellum_card::Subject::Carried(creature()), false)
                .until(Duration::EndOfTurn),
        )
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::Carried,
            to: &Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::OneOf(&Objects::Carried)),
                ])),
            ),
            amount: Amount::Carried,
        })),
    ])
    .card();
