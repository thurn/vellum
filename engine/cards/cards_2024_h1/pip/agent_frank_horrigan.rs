// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Frank Horrigan {5}{B}{G}
//! Legendary Creature — Mutant Warrior, 8/6
//!
//! Trample
//! Agent Frank Horrigan has indestructible as long as it attacked this turn.
//! Whenever Agent Frank Horrigan enters or attacks, proliferate twice. (To proliferate, choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[Effect::Proliferate, Effect::Proliferate]);

pub static CARD: CardDef = Printed::AgentFrankHorrigan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::AttackedThisTurn)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
