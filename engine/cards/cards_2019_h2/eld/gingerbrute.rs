// Generated from the card store by `just card header`: notes go below the end marker.
//! Gingerbrute {1}
//! Artifact Creature — Food Golem, 1/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! {1}: This creature can't be blocked this turn except by creatures with haste.
//! {2}, {T}, Sacrifice this creature: You gain 3 life.
// End of the generated card header.
// Provisional (unread 29d149e3ab7f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gingerbrute
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
            ),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
