// Generated from the card store by `just card header`: notes go below the end marker.
//! Sophia, Dogged Detective {1}{G}{W}{U}
//! Legendary Creature — Human Detective, 3/4
//!
//! When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective creature token with
//! trample.
//! {1}, Sacrifice an artifact token: Put a +1/+1 counter on each Dog you control.
//! Whenever a Dog you control deals combat damage to a player, create a Food token, then
//! investigate.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sophia, Dogged Detective
use crate::tokens::{FOOD, investigate};
use vellum_card::{Dealing, DealtTo, Subject};
static TINY: CardDef = Token::Tiny.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::SophiaDoggedDetective
    .abilities(&[
        when_enters(&create_tokens(you(), &TINY, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Token,
            ]))],
        ))
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dog),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Dog),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[create_tokens(you(), &FOOD, 1), investigate()])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card()
    .creating(&[&TINY, &FOOD, &crate::tokens::CLUE]);
