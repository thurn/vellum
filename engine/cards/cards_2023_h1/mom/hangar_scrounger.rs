// Generated from the card store by `just card header`: notes go below the end marker.
//! Hangar Scrounger {2}{R}
//! Creature — Dwarf Pilot, 2/1
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability = Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&may(
    you(),
    &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
));

pub static CARD: CardDef = Printed::HangarScrounger
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .card();
