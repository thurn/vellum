//! Neighbours of the instructions about the next spell a player casts ([`NextSpellEffect`]).

use vellum_card::{Effect, NextSpellEffect};

use super::super::super::super::Kind;
use super::given::{next_spell, next_spell_cost, protection};

pub(super) fn neighbours(effect: NextSpellEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        NextSpellEffect::NextSpellCantBeCountered(player) => protection(player, add),
        NextSpellEffect::NextSpellHas(player, keyword) => next_spell(player, keyword, add),
        NextSpellEffect::NextSpellCostsLess(player, less) => next_spell_cost(player, less, add),
        NextSpellEffect::NextSpellFree(player, free) => {
            super::super::next_spell::free(player, free, add);
        }
        NextSpellEffect::NextSpellMayFlash(next) => super::super::next_spell::flash(next, add),
        NextSpellEffect::NextSpellHasStorm(player, mark) => {
            super::super::next_spell::storm(player, mark, add);
        }
        NextSpellEffect::NextSpellReduction(amount) => {
            super::super::next_spell::reduction(amount, add);
        }
        NextSpellEffect::NextSpellLifeCost | NextSpellEffect::NextCascadeFor(_) => {
            add(
                Kind::Keyword,
                "next spell is as any other".to_owned(),
                Effect::NOTHING,
            );
        }
        NextSpellEffect::NextSpellCascade(spells) => {
            super::super::next_spell::cascade(spells, add);
        }
    }
}
