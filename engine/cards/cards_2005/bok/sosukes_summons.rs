// Generated from the card store by `just card header`: notes go below the end marker.
//! Sosuke's Summons {2}{G}
//! Sorcery
//!
//! Create two 1/1 green Snake creature tokens.
//! Whenever a nontoken Snake you control enters, you may return this card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread c5910876b63a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sosuke's Summons
static SNAKE: CardDef = Token::SnakeToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Snake),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SosukesSummons
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &SNAKE, 2)),
        Ability::triggered(&TRIGGER_1)
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card()
    .creating(&[&SNAKE]);
