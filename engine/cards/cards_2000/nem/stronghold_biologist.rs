// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Biologist {2}{U}
//! Creature — Human Spellshaper, 1/1
//!
//! {U}{U}, {T}, Discard a card: Counter target creature spell.
// End of the generated card header.
// Phase draft 2c2cf3a4bb0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdBiologist
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Spell,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&counter(target()))])
    .card();
