// Generated from the card store by `just card header`: notes go below the end marker.
//! Chomping Kavu {3}{G}
//! Creature — Kavu, 3/3
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability = Ability::rule_change(&blocked_by(
    Objects::This,
    BlockedBy::Matching(&power_at_most(2)),
));

pub static CARD: CardDef = Printed::ChompingKavu
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .card();
