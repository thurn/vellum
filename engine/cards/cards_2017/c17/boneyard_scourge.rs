// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Scourge {2}{B}{B}
//! Creature — Zombie Dragon, 4/3
//!
//! Flying
//! Whenever a Dragon you control dies while this card is in your graveyard, you may pay {1}{B}. If
//! you do, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BoneyardScourge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
    ))
    .in_graveyard()
    .effect(&sequence(&[
        may_pay(you(), mana("{1}{B}")),
        if_then(if_you_do(), &return_to_battlefield(this())),
    ]))])
    .card();
