// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Mob {4}{B}{B}
//! Creature — Human Berserker, 5/5
//!
//! When this creature enters, sacrifice a creature.
//! This creature can't be blocked by Saprolings.
// End of the generated card header.
// Phase draft fbe4e7efc6b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VindictiveMob
    .abilities(&[
        when_enters(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Saproling)),
        )),
    ])
    .card();
