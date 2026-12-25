// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmutation Font {5}
//! Artifact
//!
//! {T}: Create your choice of a Blood token, a Clue token, or a Food token.
//! {3}, {T}, Sacrifice three artifact tokens with different names: Search your library for an
//! artifact card, put it onto the battlefield, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{BLOOD, CLUE, FOOD};

pub static CARD: CardDef = Printed::TransmutationFont
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&Effect::Choice(ChoiceEffect::CreateOneOf {
            tokens: &[&BLOOD, &CLUE, &FOOD],
        })),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_different_names(
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Token]),
                    3,
                ),
            ],
        ))
        .as_a_sorcery()
        .effect(&search(
            you(),
            Filter::Types(Types::ARTIFACT),
            Found::OntoBattlefield,
        )),
    ])
    .card()
    .creating(&[&BLOOD, &CLUE, &FOOD]);
