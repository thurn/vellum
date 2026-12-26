// Generated from the card store by `just card header`: notes go below the end marker.
//! Novice Knight {W}
//! Creature — Human Knight, 2/3
//!
//! Defender (This creature can't attack.)
//! As long as this creature is enchanted or equipped, it can attack as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoviceKnight
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Is(
            Objects::This,
            Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
        )),
    ])
    .card();
