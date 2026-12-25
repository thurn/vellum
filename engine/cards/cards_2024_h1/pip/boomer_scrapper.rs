// Generated from the card store by `just card header`: notes go below the end marker.
//! Boomer Scrapper {1}{B}{R}
//! Creature — Human Soldier, 1/1
//!
//! Whenever this creature enters or attacks, you lose 1 life and create a Junk token. (It's an
//! artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that
//! card this turn. Activate only as a sorcery.")
//! Whenever a token you control leaves the battlefield, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread e580fb494c68, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;
static PAIRED_EFFECT_0: Effect = sequence(&[lose_life(you(), 1), create_tokens(you(), &JUNK, 1)]);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);

pub static CARD: CardDef = Printed::BoomerScrapper
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&JUNK]);
