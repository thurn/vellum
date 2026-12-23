// Generated from the card store by `just card header`: notes go below the end marker.
//! Crescent Island Temple {3}{R}
//! Legendary Enchantment — Shrine
//!
//! When Crescent Island Temple enters, for each Shrine you control, create a 1/1 red Monk creature
//! token with prowess. (Whenever you cast a noncreature spell, it gets +1/+1 until end of turn.)
//! Whenever another Shrine you control enters, create a 1/1 red Monk creature token with prowess.
// End of the generated card header.
// Provisional (proof, oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SHRINE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Shrine),
    Filter::Whose(&Players::You),
]);
const SHRINES: Amount = Amount::Count(&permanents(SHRINE_YOU_CONTROL));
const ANOTHER_SHRINE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::Another(SHRINE_YOU_CONTROL));

static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::CrescentIslandTemple
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &MONK,
            SHRINES,
            Arrival::NONE,
        )),
        Ability::triggered(&ANOTHER_SHRINE_ENTERS).effect(&create_tokens(you(), &MONK, 1)),
    ])
    .card()
    .creating(&[&MONK]);
