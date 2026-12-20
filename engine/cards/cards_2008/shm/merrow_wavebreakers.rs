// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Wavebreakers {4}{U}
//! Creature — Merfolk Soldier, 3/3
//!
//! {1}{U}, {Q}: This creature gains flying until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Phase draft 3cf3257daf84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowWavebreakers
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::UNTAP])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
