// Generated from the card store by `just card header`: notes go below the end marker.
//! Surveillance Phantasm {1}{U}
//! Creature — Bird Illusion, 2/3
//!
//! Defender, flying, vigilance
//! As long as you've scried or surveilled this turn, this creature can attack as though it didn't
//! have defender.
//! {3}{U}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurveillancePhantasm
    .keywords(
        Keywords::DEFENDER
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This))
            .only_if(&you_scried_or_surveilled()),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&surveil(you(), 1)),
    ])
    .card();
