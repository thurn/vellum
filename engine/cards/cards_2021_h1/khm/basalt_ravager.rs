// Generated from the card store by `just card header`: notes go below the end marker.
//! Basalt Ravager {3}{R}
//! Creature — Giant Wizard, 4/2
//!
//! When this creature enters, it deals X damage to any target, where X is the greatest number of
//! creatures you control that have a creature type in common.
// End of the generated card header.
// Provisional (unread 35544b2a1cef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BasaltRavager
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::GreatestSharingCreatureType(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
