// Generated from the card store by `just card header`: notes go below the end marker.
//! Will, Scion of Peace {1}{W}{U}
//! Legendary Creature — Human Wizard, 2/4
//!
//! Vigilance
//! {T}: Spells you cast this turn that are white and/or blue cost {X} less to cast, where X is the
//! amount of life you gained this turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillScionOfPeace
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLUE)]),
                SpellCost::LessBy(&Amount::Tally(
                    Players::You,
                    Tally::LifeGained,
                    Span::ThisTurn,
                )),
            ),
            Duration::EndOfTurn,
        ))])
    .card();
