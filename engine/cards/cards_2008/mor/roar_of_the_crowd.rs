// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of the Crowd {3}{R}
//! Sorcery
//!
//! Choose a creature type. Roar of the Crowd deals damage to any target equal to the number of
//! permanents you control of the chosen type.
// End of the generated card header.
// Provisional (unread 8d980a34caea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RoarOfTheCrowd
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]))),
            },
        ]))])
    .card();
