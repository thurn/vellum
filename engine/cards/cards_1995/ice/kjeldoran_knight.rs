// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Knight {W}{W}
//! Creature — Human Knight, 1/1
//!
//! Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are
//! blocked as a group. If any creatures with banding you control are blocking or being blocked by a
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! {1}{W}: This creature gets +1/+0 until end of turn.
//! {W}{W}: This creature gets +0/+2 until end of turn.
// End of the generated card header.
// Phase draft ec4e7f3473ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranKnight
    .keywords(Keywords::BANDING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
