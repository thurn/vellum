// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag of Holding {1}
//! Artifact
//!
//! Whenever you discard a card, exile that card from your graveyard.
//! {2}, {T}: Draw a card, then discard a card.
//! {4}, {T}, Sacrifice this artifact: Return all cards exiled with this artifact to their owner's
//! hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BagOfHolding
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You))
            .effect(&exile_linked(that_card_from_your_graveyard())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
