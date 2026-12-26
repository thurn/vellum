// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Bargain {2}{B}
//! Sorcery
//!
//! Exile the top thirteen cards of your library, then search your library for a card. Put that card
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicBargain
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 13)),
        search(you(), Filter::Any, Found::ToHand),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
