// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Concoction {B}
//! Enchantment
//!
//! {B}, Pay 1 life, Mill a card, Discard a card, Sacrifice this enchantment: Destroy target
//! creature.
// End of the generated card header.
// Phase draft 3ceea6f74a27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterConcoction
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::Life(1),
            CostPart::Mill(1),
            CostPart::discard(Filter::Any),
            CostPart::SACRIFICE,
        ],
    ))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();
