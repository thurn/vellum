// Generated from the card store by `just card header`: notes go below the end marker.
//! Redtooth Vanguard {1}{G}
//! Creature — Elf Warrior, 3/1
//!
//! Trample
//! Whenever an enchantment you control enters, you may pay {2}. If you do, return this card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 9b0c61b6552b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RedtoothVanguard
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ]))])
    .card();
