// Generated from the card store by `just card header`: notes go below the end marker.
//! Militia's Pride {1}{W}
//! Kindred Enchantment — Kithkin
//!
//! Whenever a nontoken creature you control attacks, you may pay {W}. If you do, create a 1/1 white
//! Kithkin Soldier creature token that's tapped and attacking.
// End of the generated card header.
// Phase draft ab9864644e08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Militia's Pride
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::MilitiasPride
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{W}")),
        if_then(
            if_you_do(),
            &create_attacking_tokens(you(), &KITHKIN_SOLDIER, 1, each_opponent()),
        ),
    ]))])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
