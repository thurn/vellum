// Generated from the card store by `just card header`: notes go below the end marker.
//! Grandmother Goby {2}{U}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue Merfolk
//! creature tokens equal to the amount of mana spent to cast that spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grandmother Goby
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::GrandmotherGoby
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&with_saved_count(
            &Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
            &sequence(&[
                counter(Objects::TriggeredOn),
                create_tokens_arriving(you(), &MERFOLK, Amount::Carried, Arrival::NONE),
            ]),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card()
    .creating(&[&MERFOLK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
