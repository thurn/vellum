// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidation Campaign {1}{U}{B}
//! Enchantment
//!
//! When this enchantment enters, each opponent loses 1 life, you gain 1 life, and you draw a card.
//! Whenever you commit a crime, you may return this enchantment to its owner's hand. (It returns
//! only from the battlefield. Targeting opponents, anything they control, and/or cards in their
//! graveyards is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntimidationCampaign
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
            draw(you(), 1),
        ]))
        .says_you()
        .joined(&[vellum_card::Join::And, vellum_card::Join::And]),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
