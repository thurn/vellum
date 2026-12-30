// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor Eisenhorn {2}{U}{B}
//! Legendary Creature — Human Inquisitor, 2/3
//!
//! You may reveal the first card you draw each turn as you draw it. Whenever you reveal an instant
//! or sorcery card this way, create Cherubael, a legendary 4/4 black Demon creature token with
//! flying.
//! Whenever Inquisitor Eisenhorn deals combat damage to a player, investigate that many times.
//! (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

use vellum_card::Subject;

/// Cherubael, the legendary 4/4 black Demon creature token with flying.
static CHERUBAEL: CardDef = Token::Cherubael.keywords(Keywords::FLYING).card();

/// "You may reveal the first card you draw each turn as you draw it. Whenever you reveal an instant
/// or sorcery card this way".
const REVEALED: Trigger = Trigger::of(
    TriggerEvent::RevealFirstDraw,
    Subject::A(instant_or_sorcery()),
);

pub static CARD: CardDef = Printed::InquisitorEisenhorn
    .abilities(&[
        Ability::triggered(&REVEALED).effect(&create_tokens(you(), &CHERUBAEL, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&do_times(&Amount::Carried, &investigate())),
    ])
    .card()
    .creating(&[&CHERUBAEL, &CLUE]);
