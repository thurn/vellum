// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx-Bone Wand {7}
//! Artifact
//!
//! Whenever you cast an instant or sorcery spell, you may put a charge counter on this artifact. If
//! you do, this artifact deals damage equal to the number of charge counters on it to any target.
// End of the generated card header.
// Provisional (unread d09bb013ea95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SphinxBoneWand
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                may(you(), &add_counters(this(), CounterKind::Charge, 1)),
                if_then(
                    Condition::Did,
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::Counters(Objects::This, CounterKind::Charge),
                    },
                ),
            ])),
    ])
    .card();
