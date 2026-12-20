// Generated from the card store by `just card header`: notes go below the end marker.
//! Unseen Walker {1}{G}
//! Creature — Dryad, 1/1
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! {1}{G}{G}: Target creature gains forestwalk until end of turn.
// End of the generated card header.
// Phase draft 01cfa19afb0e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnseenWalker
    .keywords(Keywords::FORESTWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}{G}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FORESTWALK)],
            Duration::EndOfTurn,
        ))])
    .card();
