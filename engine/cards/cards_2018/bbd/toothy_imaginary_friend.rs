// Generated from the card store by `just card header`: notes go below the end marker.
//! Toothy, Imaginary Friend {3}{U}
//! Legendary Creature — Illusion, 1/1
//!
//! Partner with Pir, Imaginative Rascal (When this creature enters, target player may put Pir into
//! their hand from their library, then shuffle.)
//! Whenever you draw a card, put a +1/+1 counter on Toothy.
//! When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToothyImaginaryFriend
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Pir, Imaginative Rascal")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Pir, Imaginative Rascal"),
        )),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It)])])
    .card();
