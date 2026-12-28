// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritualize {2}{W}
//! Instant
//!
//! Until end of turn, whenever target creature deals damage, you gain that much life.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spiritualize
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[delay_with(1, target()), draw(you(), 1)])),
        Ability::triggered(
            &Trigger::deals_damage(
                vellum_card::Subject::Carried(Filter::Any),
                vellum_card::Dealing::Any,
                vellum_card::DealtTo::Anything,
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
