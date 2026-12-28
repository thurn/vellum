// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Shard {3}
//! Artifact
//!
//! {3}, {T} or {U}, {T}: Return target creature to its owner's hand unless its controller pays {1}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalShard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{U}"))]),
        CostPart::TAP,
    ]))
    .target(&TargetSpec::creature())
    .effect(&unless_pays(
        &return_to_hand(target()),
        its_controller(),
        mana("{1}"),
    ))])
    .card();
