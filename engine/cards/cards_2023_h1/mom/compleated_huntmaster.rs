// Generated from the card store by `just card header`: notes go below the end marker.
//! Compleated Huntmaster {2}{B}
//! Creature — Phyrexian Elf Warrior, 2/3
//!
//! {1}, {T}, Sacrifice another creature or artifact: Incubate 3. (Create an Incubator token with
//! three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
// End of the generated card header.
// Provisional (unread 5fd3e008be2e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompleatedHuntmaster
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ])),
        ],
    ))
    .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
