// Generated from the card store by `just card header`: notes go below the end marker.
//! Krenko, Tin Street Kingpin {2}{R}
//! Legendary Creature — Goblin, 1/2
//!
//! Whenever Krenko attacks, put a +1/+1 counter on it, then create a number of 1/1 red Goblin
//! creature tokens equal to Krenko's power.
// End of the generated card header.
// Provisional (unread 7999ce65f0be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Krenko, Tin Street Kingpin
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::KrenkoTinStreetKingpin
    .abilities(&[whenever_attacks(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        create_tokens_arriving(you(), &GOBLIN, Amount::Power(Objects::This), Arrival::NONE),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card()
    .creating(&[&GOBLIN]);
