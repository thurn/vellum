// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Witness {2}{W}
//! Creature — Human Spellshaper, 2/2
//!
//! {1}{W}, {T}, Discard a card: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft cb12e9e48b0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoutWitness
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
