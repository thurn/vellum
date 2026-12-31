//! What a cost takes, as the prompt that pays it names it.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::Filter;
use crate::cost::{Chosen, CostAction, Measure};
use crate::ids::Zone;
use crate::{Ability, AbilityKind, Behavior, CardDef, Effect, FaceIx, KeywordEffect, Words};

impl Ctx {
    /// "Tap two untapped creatures you control that share a creature type".
    pub(super) fn taps_sharing_a_type(&mut self, chosen: Chosen, n: u8) -> String {
        format!("tap {}", self.untapped_sharing_a_type(chosen, n))
    }

    /// "Two untapped creatures you control that share a creature type", or with one left to choose,
    /// "an untapped creature you control that shares a creature type" with the one before.
    fn untapped_sharing_a_type(&mut self, chosen: Chosen, n: u8) -> String {
        let measure = Measure::Count(n);
        let things = self.untapped_things(Chosen { measure, ..chosen });
        let share = if n == 1 { "shares" } else { "share" };
        format!("{things} that {share} a creature type")
    }
}

/// The action that the cumulative upkeep `ability` of the face `face` of `def` asks its controller
/// to take, as the card words it but without the full stop: "Draw a card".
pub fn render_upkeep_action(
    def: &'static CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
) -> Option<String> {
    let Behavior::Data(Effect::Keyword(KeywordEffect::CumulativeUpkeepAction(upkeep))) =
        ability.body()
    else {
        return None;
    };
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::of_face(def.face(face), def.face_name(face))
    };
    let said = ctx.cumulative_upkeep_action_text(upkeep);
    Some(said.trim_end_matches('.').to_owned())
}

/// What a cost that taps `n` creatures with a creature type in common taps, read through text
/// changes: "two untapped creatures you control that share a creature type".
pub fn render_tapped_sharing_a_type(filter: Filter, n: u8, words: &Words) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Activated)
    };
    let chosen = Chosen {
        zone: Zone::Battlefield,
        filter,
        other: false,
        measure: Measure::SharedCreatureType(n),
    };
    ctx.untapped_sharing_a_type(chosen, n)
}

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

/// What a cost that untaps permanents untaps, read through text changes: "two tapped creatures you
/// control".
pub fn render_untapped_permanents(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Activated)
    };
    let untaps = ctx.chosen(CostAction::Untap, chosen)?;
    untaps.strip_prefix("untap ").map(ToOwned::to_owned)
}
