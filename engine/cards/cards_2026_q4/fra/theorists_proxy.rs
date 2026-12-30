// Generated from the card store by `just card header`: notes go below the end marker.
//! Theorist's Proxy {1}{U}
//! Creature — Illusion, 0/3
//!
//! Flash
//! When this creature enters, empower Jace 3. (Put three loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! {U}, Sacrifice this creature: The next spell you cast this turn can't be countered.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheoristsProxy
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(3))),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellCantBeCountered(you())),
        )),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
