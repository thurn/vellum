// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Witch {1}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {X}{B}, {T}, Discard a card: Target creature gets +X/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9a0c850517c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacklingWitch
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
        Duration::EndOfTurn,
    ))])
    .card();
