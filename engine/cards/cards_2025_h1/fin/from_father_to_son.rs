// Generated from the card store by `just card header`: notes go below the end marker.
//! From Father to Son {1}{W}
//! Sorcery
//!
//! Search your library for a Vehicle card, reveal it, and put it into your hand. If this spell was
//! cast from a graveyard, put that card onto the battlefield instead. Then shuffle.
//! Flashback {4}{W}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VEHICLE: Filter = Filter::Subtype(Subtype::Vehicle);

pub static CARD: CardDef = Printed::FromFatherToSon
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}{W}{W}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &search(you(), VEHICLE, Found::ThatCardOntoBattlefield),
        &search(you(), VEHICLE, Found::RevealToHand),
    ))])
    .card();
