// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Biologist {2}{U}
//! Creature — Human Spellshaper, 1/1
//!
//! {U}{U}, {T}, Discard a card: Counter target creature spell.
// End of the generated card header.
// Provisional (unread 2c2cf3a4bb0c, rulings, ui): `just set debt` says what is left to settle.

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
