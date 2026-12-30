// Generated from the card store by `just card header`: notes go below the end marker.
//! Deal Broker {3}
//! Artifact Creature — Construct, 2/3
//!
//! Draft this card face up.
//! Immediately after the draft, you may reveal a card in your card pool. Each other player may
//! offer you one card in their card pool in exchange. You may accept any one offer.
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DealBroker
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::ExchangeAfterDraft),
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
