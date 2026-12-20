// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Walkers {1}{W}{W}
//! Creature — Human Beast Soldier, 2/2
//!
//! {G}: This creature gains banding until end of turn. (Any creatures with banding, and up to one
//! without, can attack in a band. Bands are blocked as a group. If any creatures with banding you
//! control are blocking or being blocked by a creature, you divide that creature's combat damage,
//! not its controller, among any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Phase draft c030d0451470: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastWalkers
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::BANDING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
