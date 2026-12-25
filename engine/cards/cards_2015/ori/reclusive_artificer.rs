// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclusive Artificer {2}{U}{R}
//! Creature — Human Artificer, 2/3
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, you may have it deal damage to target creature equal to the number of
//! artifacts you control.
// End of the generated card header.
// Provisional (unread c50296fd1230, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclusiveArtificer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ))])
    .card();
