// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyranid Invasion {3}{G}
//! Sorcery
//!
//! Create a number of 3/3 green Tyranid Warrior creature tokens with trample equal to the number of
//! opponents you have.
// End of the generated card header.
// Provisional (unread c69a9ac6d38b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tyranid Invasion
static TYRANID_WARRIOR: CardDef = Token::TyranidWarriorToken
    .keywords(Keywords::TRAMPLE)
    .card();

pub static CARD: CardDef = Printed::TyranidInvasion
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &TYRANID_WARRIOR,
        Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&TYRANID_WARRIOR]);
