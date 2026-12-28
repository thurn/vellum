// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Shard {3}
//! Artifact
//!
//! {3}, {T} or {G}, {T}: Target creature gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartwoodShard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{G}"))]),
        CostPart::TAP,
    ]))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .card();
