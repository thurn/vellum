// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Frank Horrigan {5}{B}{G}
//! Legendary Creature — Mutant Warrior, 8/6
//!
//! Trample
//! Agent Frank Horrigan has indestructible as long as it attacked this turn.
//! Whenever Agent Frank Horrigan enters or attacks, proliferate twice. (To proliferate, choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PROLIFERATE_TWICE: Effect = sequence(&[Effect::Proliferate, Effect::Proliferate]);

pub static CARD: CardDef = Printed::AgentFrankHorrigan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::AttackedThisTurn)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        when_enters(&PROLIFERATE_TWICE),
        whenever_attacks(&PROLIFERATE_TWICE).in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
