// Generated from the card store by `just card header`: notes go below the end marker.
//! Surtland Flinger {3}{R}{R}
//! Creature — Giant Berserker, 4/6
//!
//! Whenever this creature attacks, you may sacrifice another creature. When you do, this creature
//! deals damage equal to the sacrificed creature's power to any target. If the sacrificed creature
//! was a Giant, this creature deals twice that much damage instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SurtlandFlinger
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(you(), &sacrifice_another(you(), creature())),
            if_else(
                Condition::Is(Objects::Sacrificed, Filter::Subtype(Subtype::Giant)),
                &reflexive_carrying(
                    Condition::Did,
                    1,
                    &Amount::Times(2, &Amount::Power(Objects::Sacrificed)),
                ),
                &reflexive_carrying(Condition::Did, 1, &Amount::Power(Objects::Sacrificed)),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();
