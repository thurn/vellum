// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Dreadmaw {4}{B}
//! Creature — Zombie Crocodile, 4/4
//!
//! Defender
//! {1}{G}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness.
// End of the generated card header.
// Phase draft 9f73fa95d062: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KheruDreadmaw
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
