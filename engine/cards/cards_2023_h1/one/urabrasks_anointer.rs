// Generated from the card store by `just card header`: notes go below the end marker.
//! Urabrask's Anointer {3}{R}
//! Artifact Creature — Phyrexian Wizard, 4/2
//!
//! When this creature enters, it deals X damage to any target, where X is the number of permanents
//! you control with oil counters on them.
// End of the generated card header.
// Provisional (unread 1cb15868a98d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::UrabrasksAnointer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                with_counter(CounterKind::Oil),
            ]))),
        })])
    .card();
