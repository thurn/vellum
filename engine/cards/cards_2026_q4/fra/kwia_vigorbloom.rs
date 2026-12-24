// Generated from the card store by `just card header`: notes go below the end marker.
//! Kwia Vigorbloom {3}{G}{W}{W}
//! Legendary Creature — Elder Sphinx, 6/6
//!
//! Flying, vigilance, lifelink, ward {2}
//! Whenever you gain life, create a colorless artifact token named Lotus with "{T}, Sacrifice this
//! token: Add three mana of any one color." This ability triggers only once each turn.
// End of the generated card header.
// Phase draft 36792e055624: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Kwia Vigorbloom
static LOTUS: CardDef = Token::Lotus
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3))])
    .card();

pub static CARD: CardDef = Printed::KwiaVigorbloom
    .keywords(
        Keywords::FLYING
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &LOTUS, 1)),
    ])
    .card()
    .creating(&[&LOTUS]);
