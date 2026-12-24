// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantiform {3}{G}{G}
//! Enchantment — Aura
//!
//! Kicker {4}
//! Enchant creature
//! Enchanted creature has base power and toughness 8/8 and has trample.
//! When this Aura enters, if it was kicked, you may search your library for a card named
//! Gigantiform, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 7ceb8983e48d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigantiform
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&may(
                you(),
                &search(you(), Filter::Named("Gigantiform"), Found::OntoBattlefield),
            )),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
