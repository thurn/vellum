// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorn-Blade Berserker {B}
//! Creature — Human Berserker, 0/1
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! {1}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability =
    Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1));

pub static CARD: CardDef = Printed::ScornBladeBerserker
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .card();
