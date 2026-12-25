// Generated from the card store by `just card header`: notes go below the end marker.
//! Raving Visionary {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {U}, {T}: Draw a card, then discard a card.
//! Delirium — {2}{U}, {T}: Draw a card. Activate only if there are four or more card types among
//! cards in your graveyard.
// End of the generated card header.
// Provisional (unread cea1d9fd28b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavingVisionary
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
