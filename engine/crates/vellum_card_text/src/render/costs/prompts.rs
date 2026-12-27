//! What a cost takes, as the prompt that pays it names it.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::cost::Chosen;
use crate::Filter;
use crate::{AbilityKind, Words};

/// What craft's materials are, whichever zone they lie in, read through text changes: "a
/// creature", "one or more Dinosaurs". Materials of any kind are cards ("one or more cards").
pub fn render_materials(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    let kind = if matches!(chosen.filter, Filter::Any) {
        Kind::Card(None)
    } else {
        Kind::Permanent
    };
    let chosen = Chosen {
        other: false,
        ..chosen
    };
    ctx.chosen_things(chosen, kind)
}

/// What a graveyard cost chooses, for a prompt that shows the graveyard: "one or more creature
/// cards". Read through text changes.
pub fn render_cost_cards(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        zone_shown: true,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.chosen_things(chosen, Kind::Card(None))
}

/// The spells a cost takes off the stack, read through text changes: "an instant or sorcery
/// spell you control".
pub fn render_cost_spells(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Activated)
    };
    let things = ctx.chosen_things(chosen, Kind::Spell)?;
    Some(format!("{things} you control"))
}

/// What a battlefield cost chooses, with its article or count, read through text changes.
pub fn render_cost_permanents(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.chosen_things(chosen, Kind::Permanent)
}
