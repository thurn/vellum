// Generated from the card store by `just card header`: notes go below the end marker.
//! Zada's Commando {1}{R}
//! Creature — Goblin Archer Ally, 2/1
//!
//! First strike
//! Cohort — {T}, Tap an untapped Ally you control: This creature deals 1 damage to target opponent
//! or planeswalker.
// End of the generated card header.
// Provisional (unread 2996c6b0228c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ZadasCommando
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrOpponent,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(1))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
