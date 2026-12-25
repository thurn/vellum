// Generated from the card store by `just card header`: notes go below the end marker.
//! Khalni Hydra {G}{G}{G}{G}{G}{G}{G}{G}
//! Creature — Hydra, 8/8
//!
//! This spell costs {G} less to cast for each green creature you control.
//! Trample
// End of the generated card header.
// Provisional (unread 94d2a33322e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhalniHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessManaForEach(&(
            mana("{G}"),
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
        )),
    ))
    .on_the_stack()])
    .card();
