// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Channeler {2}{R}
//! Creature — Human Spellshaper, 2/2
//!
//! {1}{R}, {T}, Discard a card: Target creature gets +1/-1 and gains haste until end of turn.
// End of the generated card header.
// Phase draft d0761d88a81c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneChanneler
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[
            Modification::ModifyPt(1, -1),
            Modification::AddKeywords(Keywords::HASTE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
