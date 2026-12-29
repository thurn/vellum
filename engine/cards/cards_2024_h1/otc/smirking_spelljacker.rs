// Generated from the card store by `just card header`: notes go below the end marker.
//! Smirking Spelljacker {4}{U}
//! Creature — Djinn Wizard Rogue, 3/3
//!
//! Flash
//! Flying
//! When this creature enters, exile target spell an opponent controls.
//! Whenever this creature attacks, if a card is exiled with it, you may cast the exiled card
//! without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmirkingSpelljacker
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&exists(&Objects::ExiledWithThis))
            .effect(&may_cast_free(you(), exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
