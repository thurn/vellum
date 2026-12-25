// Generated from the card store by `just card header`: notes go below the end marker.
//! Tin Street Dodger {R}
//! Creature — Goblin Rogue, 1/1
//!
//! Haste
//! {R}: This creature can't be blocked this turn except by creatures with defender.
// End of the generated card header.
// Provisional (unread 8f9d0285e7c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinStreetDodger
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::DEFENDER)),
            ),
            Duration::EndOfTurn,
        )),
    ])
    .card();
