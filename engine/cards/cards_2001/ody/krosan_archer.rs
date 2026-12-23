// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Archer {3}{G}
//! Creature — Centaur Archer, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! {G}, Discard a card: This creature gets +0/+2 until end of turn.
// End of the generated card header.
// Phase draft 0c9f23bcf29f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanArcher
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(0, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
