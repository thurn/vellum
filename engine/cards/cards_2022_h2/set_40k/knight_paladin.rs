// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight Paladin {5}
//! Artifact — Vehicle, 6/6
//!
//! Trample
//! Rapid-fire Battle Cannon — When this Vehicle enters, it deals 4 damage to each opponent.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 1e638409b6a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightPaladin
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(4),
        }),
        Ability::crew(1),
    ])
    .flavor_words(&[FlavorWord::new(0, "Rapid-fire Battle Cannon")])
    .card();
