// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Strength {2}{G}
//! Enchantment
//!
//! When this enchantment enters, create a 4/2 green Beast creature token.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread fb84064c8903, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trial of Strength
static BEAST: CardDef = Token::BeastToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Cartouche),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrialOfStrength
    .abilities(&[
        when_enters(&create_tokens(you(), &BEAST, 1)),
        Ability::triggered(&TRIGGER_1).effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[&BEAST]);
