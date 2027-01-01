//! What activating an ability is called and what it costs.

use vellum_engine::card::{ManaCost, ObjectAbility};
use vellum_engine::{GameTable, Layout, Observation};
use vellum_messages::{Arg, Msg};

use super::super::WayKeyword;
use super::super::costs::{cost_text, cycling_cost, total_loyalty};

use super::face_ability;

/// The effective cost of activating the ability in the current position, if the viewer knows
/// the card.
pub(super) fn activated_cost<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<Msg> {
    let (card, face, ability) = face_ability(t, obs, slot, ability)?;
    let ability = t.def(card).face(face).ability(ability);
    let mut cost = *ability.cost();
    if costs_nothing(t, obs, slot, ability) {
        cost = vellum_card::Cost::mana(ManaCost::NONE);
    }
    cost.mana = activation_mana(t, obs, slot, ability).unwrap_or(cost.mana);
    if ability.is_cycling() {
        return Some(cycling_cost(cost));
    }
    cost = total_loyalty(t, obs, slot, cost);
    Some(cost_text(
        &cost,
        ability.exiles_permanent(),
        ability.is_crew() || ability.taps_for_keyword(),
        t.def(card).face_name(face),
        |part| vellum_card_text::render_activation_part(t.def(card), face, ability, part),
    ))
}

/// Whether the player pays {0} rather than the cost of `ability` of the object in `slot`, as Forge
/// Anew says of the first equip ability of a turn.
pub(super) fn costs_nothing<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> bool {
    obs.controller_or_owner(slot).is_some_and(|player| {
        vellum_engine::activation_costs_nothing(obs.shown(), t, player, slot, ability)
    })
}

pub(super) fn activation_mana<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> Option<ManaCost> {
    let player = obs.controller_or_owner(slot)?;
    vellum_engine::activation_mana(obs.shown(), t, player, slot, ability).ok()
}

/// Whether activating ability `ability` of the object in `slot` is ninjutsu
/// ([`vellum_card::Ability::is_ninjutsu`]), as far as the viewer of `obs` knows the card.
pub fn activates_ninjutsu<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    face_ability(t, obs, slot, ability)
        .is_some_and(|(c, face, a)| t.def(c).face(face).ability(a).is_ninjutsu())
}

/// The label of activating ability `ability` of the object in `slot`, which is named `card`:
/// the card and the cost as Oracle text writes them, or what one of reconfigure's two abilities
/// does, since both have the same cost (`sybcO8S7x6A 15:32.83`), or ninjutsu by its keyword, as
/// Arena names it over its frame in the card's "Choose One" (`0VsYGs88NXA 27:51.75`), where the
/// frame shows its cost.
pub(super) fn activate_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
    card: Arg,
) -> Msg {
    let keyword = face_ability(t, obs, slot, ability)
        .and_then(|(c, face, a)| WayKeyword::of(t.def(c).face(face).ability(a)));
    match keyword {
        Some(WayKeyword::Ninjutsu) => return Msg::prompt_candidate_ninjutsu(),
        Some(WayKeyword::Attach) => return Msg::prompt_candidate_attach(),
        Some(WayKeyword::Unattach) => return Msg::prompt_candidate_unattach(),
        _ => {}
    }
    match activated_cost(t, obs, slot, ability) {
        Some(cost) => Msg::prompt_candidate_activate_cost(card, cost),
        None => Msg::prompt_candidate_activate(card),
    }
}
