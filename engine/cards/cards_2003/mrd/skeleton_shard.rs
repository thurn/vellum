// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Shard {3}
//! Artifact
//!
//! {3}, {T} or {B}, {T}: Return target artifact creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletonShard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{B}"))]),
        CostPart::TAP,
    ]))
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        creature(),
        yours(),
    ])))
    .effect(&return_to_hand(target()))])
    .card();
