// Generated from the card store by `just card header`: notes go below the end marker.
//! Eusocial Engineering {3}{G}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, create a 2/2 colorless Robot artifact creature
//! token.
//! Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this enchantment at
//! the beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Eusocial Engineering
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::EusocialEngineering
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&create_tokens(you(), &ROBOT, 1))])
    .casting(&[CastingOption::warp(mana("{1}{G}"))])
    .card()
    .creating(&[&ROBOT]);
