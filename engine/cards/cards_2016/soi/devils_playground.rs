// Generated from the card store by `just card header`: notes go below the end marker.
//! Devils' Playground {4}{R}{R}
//! Sorcery
//!
//! Create four 1/1 red Devil creature tokens. They have "When this token dies, it deals 1 damage to
//! any target."
// End of the generated card header.
// Provisional (unread dc67a60d50e5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Devils' Playground
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::DevilsPlayground
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &DEVIL, 4))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
