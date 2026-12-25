// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Thrillseeker {2}{R}
//! Creature — Vampire Warrior, 1/1
//!
//! Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's
//! another creature, it gains the following ability until end of turn.)
//! {1}, Sacrifice this creature: It deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const GRANTED: Ability = Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Power(Objects::This),
    });

pub static CARD: CardDef = Printed::VoldarenThrillseeker
    .abilities(&[
        backup(&sequence(&backup_effects(2, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
