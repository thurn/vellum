// Generated from the card store by `just card header`: notes go below the end marker.
//! Balloon Peddler {2}{U}
//! Creature — Human Spellshaper, 2/2
//!
//! {U}, {T}, Discard a card: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 5234881c105d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalloonPeddler
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
