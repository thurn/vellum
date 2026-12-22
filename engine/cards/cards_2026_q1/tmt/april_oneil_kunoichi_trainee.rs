// Generated from the card store by `just card header`: notes go below the end marker.
//! April O'Neil, Kunoichi Trainee {1}{W}
//! Legendary Creature — Human Ninja, 2/2
//!
//! When April O'Neil enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! April O'Neil can't be blocked by creatures with power 3 or greater.
// End of the generated card header.
// Phase draft 649fa7461875: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AprilOneilKunoichiTrainee
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(3)),
        )),
    ])
    .card();
