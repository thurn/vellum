// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Machinist {2}{U}
//! Creature — Human Spellshaper, 1/1
//!
//! {U}{U}, {T}, Discard a card: Counter target noncreature spell.
// End of the generated card header.
// Provisional (unread 83d7b51b3518, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdMachinist
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Spell,
        Filter::Not(&Filter::Types(Types::CREATURE)),
    ))
    .effect(&counter(target()))])
    .card();
