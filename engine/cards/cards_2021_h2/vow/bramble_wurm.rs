// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Wurm {6}{G}
//! Creature — Wurm, 7/6
//!
//! Reach, trample
//! When this creature enters, you gain 5 life.
//! {2}{G}, Exile this card from your graveyard: You gain 5 life.
// End of the generated card header.
// Phase draft 2feeee229755: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrambleWurm
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        when_enters(&gain_life(you(), 5)),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&gain_life(you(), 5)),
    ])
    .card();
