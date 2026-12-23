// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Forebear {1}{W}
//! Creature — Spirit Warrior, 3/1
//!
//! Whenever a creature you control dies while this card is in your graveyard, you may pay {1}{W}.
//! If you do, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::FuriousForebear
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::All(&[creature(), yours()])),
    ))
    .in_graveyard()
    .effect(&sequence(&[
        may_pay(you(), mana("{1}{W}")),
        if_then(if_you_do(), &return_to_hand(this())),
    ]))])
    .card();
