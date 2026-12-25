// Generated from the card store by `just card header`: notes go below the end marker.
//! Signal Pest {1}
//! Artifact Creature — Pest, 0/1
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! This creature can't be blocked except by creatures with flying or reach.
// End of the generated card header.
// Provisional (unread 445554cb3b03, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SignalPest
    .abilities(&[
        Ability::battle_cry(),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::AnyOf(&[
                Filter::Keywords(Keywords::FLYING),
                Filter::Keywords(Keywords::REACH),
            ])),
        )),
    ])
    .card();
