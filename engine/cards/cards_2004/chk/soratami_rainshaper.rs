// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Rainshaper {2}{U}
//! Creature — Moonfolk Wizard, 2/1
//!
//! Flying
//! {3}, Return a land you control to its owner's hand: Target creature you control gains shroud
//! until end of turn. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 8c90552efd94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiRainshaper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::SHROUD)],
        Duration::EndOfTurn,
    ))])
    .card();
