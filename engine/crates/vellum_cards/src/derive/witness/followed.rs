//! Positions from which the generator plays some of a card's openings again, after every other
//! opening, each followed by an action of player 0's that shows what the opening changed.

use vellum_engine::card::{AbilityKind, Behavior, CardDef, Effect};
use vellum_scenario::Action;
use vellum_scenario_types::ME;

use super::Witness;
use super::damage::prevention_followed;
use super::regeneration::{DESTROY_ALL_CREATURES, target_shields};
use crate::names;

/// A position to play some of a card's openings from again, and what player 0 does after each.
pub(in crate::derive) struct Followed {
    pub(in crate::derive) witness: &'static Witness,
    /// The labels of the openings to play from it, or every opening when `None`.
    pub(in crate::derive) only: Option<Vec<String>>,
    /// What player 0 tries once the opening has resolved, if anything.
    pub(in crate::derive) then: Option<Action>,
}

/// The labels of the openings that play an ability of `def` with an instruction `wanted`
/// accepts: "cast" for a spell, "activate ability <i>" for an activated ability.
pub(super) fn openings_with(def: &CardDef, wanted: &impl Fn(&Effect) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for face in def.faces {
        for (i, ability) in face.abilities.iter().enumerate() {
            let Behavior::Data(effect) = ability.body() else {
                continue;
            };
            if !effect.any(wanted) {
                continue;
            }
            let label = match ability.kind() {
                AbilityKind::Spell => "cast".to_owned(),
                AbilityKind::Activated => format!("activate ability {i}"),
                _ => continue,
            };
            if !out.contains(&label) {
                out.push(label);
            }
        }
    }
    out
}

/// The positions the generator plays `def`'s openings from again after every other: Day of
/// Judgment after each ability that regenerates, a shield on each object a destroy
/// instruction may take that the ordinary witnesses leave unshielded, and damage to every
/// player or creature after each ability that prevents damage to one.
pub(in crate::derive) fn followed(def: &'static CardDef) -> Vec<Followed> {
    let mut out = Vec::new();
    let regenerating = openings_with(def, &|e| matches!(e, Effect::Regenerate(_)));
    if !regenerating.is_empty() {
        out.push(Followed {
            witness: &DESTROY_ALL_CREATURES,
            only: Some(regenerating),
            then: Some(ME.casts(names::DAY_OF_JUDGMENT)),
        });
    }
    out.extend(target_shields(def).into_iter().map(|witness| Followed {
        witness,
        only: None,
        then: None,
    }));
    out.extend(
        super::aggregates::late_aggregate_witnesses(def)
            .into_iter()
            .map(|witness| Followed {
                witness,
                only: None,
                then: None,
            }),
    );
    out.extend(
        super::library::late_library_witnesses(def)
            .into_iter()
            .map(|witness| Followed {
                witness,
                only: None,
                then: None,
            }),
    );
    out.extend(prevention_followed(def));
    out
}
