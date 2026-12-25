// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Bondwarden {W}
//! Creature — Human Scout, 0/1
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability = Ability::triggered(&Trigger::DIES)
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&put_counters_of(this(), target()));

pub static CARD: CardDef = Printed::EnduringBondwarden
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
