// Generated from the card store by `just card header`: notes go below the end marker.
//! Manor Gargoyle {5}
//! Artifact Creature — Gargoyle, 4/4
//!
//! Defender
//! This creature has indestructible as long as it has defender.
//! {1}: Until end of turn, this creature loses defender and gains flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManorGargoyle
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Is(this(), Filter::Keywords(Keywords::DEFENDER))),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::DEFENDER),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
