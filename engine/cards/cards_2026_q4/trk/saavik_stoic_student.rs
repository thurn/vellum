// Generated from the card store by `just card header`: notes go below the end marker.
//! Saavik, Stoic Student {4}{W}
//! Legendary Creature — Vulcan Advisor, 2/2
//!
//! Flash
//! Federation — When Saavik enters, she deals X damage to target attacking or blocking creature an
//! opponent controls, where X is the number of creature types among non-Borg creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEDERATION: Amount = Amount::Distinct(
    Quality::CreatureType,
    &permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Borg)),
    ])),
);

pub static CARD: CardDef = Printed::SaavikStoicStudent
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: FEDERATION,
        })])
    .flavor_words(&[FlavorWord::new(0, "Federation")])
    .card();
