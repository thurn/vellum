// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan, Scion of War {1}{B}{R}
//! Legendary Creature — Human Wizard, 4/2
//!
//! Menace
//! {T}: Spells you cast this turn that are black and/or red cost {X} less to cast, where X is the
//! amount of life you lost this turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowanScionOfWar
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]),
                SpellCost::LessBy(&Amount::Tally(
                    Players::You,
                    Tally::LifeLost,
                    Span::ThisTurn,
                )),
            ),
            Duration::EndOfTurn,
        ))])
    .card();
