// Generated from the card store by `just card header`: notes go below the end marker.
//! Kels, Fight Fixer {2}{B}{B}
//! Legendary Creature — Azra Warlock, 4/3
//!
//! Menace
//! Whenever you sacrifice a creature, you may pay {U/B}. If you do, draw a card. ({U/B} can be paid
//! with either {U} or {B}.)
//! {1}, Sacrifice a creature: Kels gains indestructible until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::KelsFightFixer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::sacrifices(
            Players::You,
            Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{U/B}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
