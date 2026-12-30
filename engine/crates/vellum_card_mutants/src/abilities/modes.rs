//! Neighbours of the modes of a modal spell or ability: how many are chosen, and each mode's
//! pawprints, targets and instructions.

use vellum_card::{Ability, Effect, Modal, Mode, ModeCount};

use super::{Kind, Placed, at_node, effects, instruction_check, leak, leak_slice, operands};

/// The numbers of pawprints one fewer and one more than `pawprints`, neither of them 0: none for
/// a modal that counts modes, which has 0.
fn one_away(pawprints: u8) -> impl Iterator<Item = u8> {
    [pawprints.saturating_sub(1), pawprints + 1]
        .into_iter()
        .filter(move |&other| pawprints != 0 && other != 0)
}

/// `ability` with one pawprint more or fewer to spend on the modes of `modal`, or to pay for one
/// of them (see CR 700.2i), or with another escalate cost or chooser
/// ([`escalate_neighbours`]).
fn price_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
    valid: &Placed,
) -> Vec<(String, Kind, String, Ability)> {
    let budgets = one_away(modal.choose.budget).map(|budget| {
        let choose = ModeCount::pawprints(budget);
        let changed = ability.with_modes(leak(Modal { choose, ..*modal }));
        let name = format!("up to {budget} pawprints");
        (format!("{at}, modes"), Kind::Amount, name, changed)
    });
    let weights = modal.modes.iter().enumerate().flat_map(|(m, mode)| {
        one_away(mode.pawprints).map(move |pawprints| {
            let mut modes = modal.modes.to_vec();
            modes[m] = mode.pawprints(pawprints);
            let changed = ability.with_modes(leak(Modal {
                modes: leak_slice(modes),
                ..*modal
            }));
            let name = format!("{pawprints} pawprints");
            (format!("{at}, mode {m}"), Kind::Amount, name, changed)
        })
    });
    (budgets.chain(weights))
        .filter(|(.., changed)| valid(*changed).is_ok())
        .chain(escalate_neighbours(ability, modal, at))
        .collect()
}

/// `ability` where each mode of `modal` beyond the first costs nothing, or one generic mana more
/// than escalate says (see CR 702.120a), or whose controller chooses the mode an opponent would.
fn escalate_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
) -> Vec<(String, Kind, String, Ability)> {
    if ability.escalation_part().is_some() {
        // A modal spell ability says nothing besides its modes and escalate.
        return vec![(
            format!("{at}, modes"),
            Kind::AdditionalCost,
            "no escalate".to_owned(),
            Ability::modal(modal),
        )];
    }
    // The controller chooses the mode in the opponent's place.
    if ability.is_mode_chosen_by_opponent() {
        return vec![(
            format!("{at}, modes"),
            Kind::EffectPlayers,
            "you choose the mode".to_owned(),
            Ability::modal(modal),
        )];
    }
    if !modal.escalates() {
        return Vec::new();
    }
    let dearer = modal
        .escalate
        .map_generic(|generic| generic.saturating_add(1));
    [
        ("no escalate", vellum_card::ManaCost::NONE),
        ("escalate for one more generic mana", dearer),
    ]
    .map(|(name, escalate)| {
        let changed = ability.with_modes(leak(Modal { escalate, ..*modal }));
        let node = format!("{at}, modes");
        (node, Kind::AdditionalCost, name.to_owned(), changed)
    })
    .to_vec()
}

/// The neighbours of the amount a modal chooses "up to".
fn up_to_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    // The amount of "choose any number instead" says nothing: it only marks the wording.
    let Some(&amount) = modal.choose.up_to else {
        return;
    };
    if modal.any_number_if_kicked() {
        return;
    }
    let choosing = |choose| ability.with_modes(leak(Modal { choose, ..*modal }));
    let found = at_node(&format!("{at}, modes"), || {
        operands::amounts_matching(amount, &|changed| {
            valid(choosing(ModeCount {
                up_to: Some(leak(changed)),
                ..modal.choose
            }))
            .is_ok()
        })
    });
    for (name, changed) in found {
        out.push((
            format!("{at}, modes"),
            Kind::Amount,
            format!("up to {name}"),
            choosing(ModeCount {
                up_to: Some(leak(changed)),
                ..modal.choose
            }),
        ));
    }
}

/// A mode numbers its targets from zero. Rebuild only that mode when checking a
/// target or instruction, leaving the other modes and their targets alone.
pub(super) fn mode_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    let choosing = |choose| ability.with_modes(leak(Modal { choose, ..*modal }));
    // The mode is always picked at random, or its controller always chooses it.
    if modal.choose.random && modal.extra.is_some() {
        let always = |name: &str, choose| {
            let changed = ability.with_modes(leak(Modal {
                choose,
                extra: None,
                ..*modal
            }));
            (
                format!("{at}, modes"),
                Kind::Keyword,
                name.to_owned(),
                changed,
            )
        };
        out.push(always("at random even so", modal.choose));
        out.push(always("never at random", ModeCount::ONE));
    }
    // A mode chosen before may be chosen again.
    if modal.choose.unchosen {
        out.push((
            format!("{at}, modes"),
            Kind::TriggerFrequency,
            "any mode, chosen before or not".to_owned(),
            choosing(ModeCount {
                unchosen: false,
                this_turn: false,
                ..modal.choose
            }),
        ));
        // Until the source leaves, or until the turn ends.
        out.push((
            format!("{at}, modes"),
            Kind::TriggerFrequency,
            if modal.choose.this_turn {
                "no mode chosen on an earlier turn"
            } else {
                "no mode chosen this turn"
            }
            .to_owned(),
            choosing(ModeCount {
                this_turn: !modal.choose.this_turn,
                ..modal.choose
            }),
        ));
    }
    out.extend(price_neighbours(ability, modal, at, valid));
    up_to_neighbours(ability, modal, at, valid, out);
    if let Some(shared) = modal.shared {
        let base = *ability;
        let with_shared = move |shared: &'static Effect| {
            base.with_modes(leak(Modal {
                shared: Some(shared),
                ..*modal
            }))
        };
        let targets = modal.modes.first().map_or(&[][..], |mode| mode.targets);
        let mut effects = Vec::new();
        super::super::targets::targeting(targets, || {
            effects::checking(Some(instruction_check(valid, with_shared)), || {
                effects::effect_neighbours(shared, &format!("{at}, shared"), &mut effects);
            });
        });
        for (node, kind, name, changed) in effects {
            out.push((node, kind, name, with_shared(leak(changed))));
        }
    }
    for (m, mode) in modal.modes.iter().enumerate() {
        let base = *ability;
        let with_mode = move |changed: Mode| {
            let mut modes = modal.modes.to_vec();
            modes[m] = changed;
            base.with_modes(leak(Modal {
                modes: leak_slice(modes),
                ..*modal
            }))
        };
        let at = format!("{at}, mode {m}");
        let mut effects = Vec::new();
        let mode = *mode;
        let check = instruction_check(valid, move |effect| with_mode(Mode { effect, ..mode }));
        super::super::targets::targeting(mode.targets, || {
            super::super::targets::target_neighbours(
                mode.targets,
                &at,
                |targets| with_mode(Mode { targets, ..mode }),
                valid,
                out,
            );
            effects::checking(Some(check), || {
                effects::effect_neighbours(mode.effect, &at, &mut effects);
            });
        });
        for (node, kind, neighbour, changed) in effects {
            let effect = leak(changed);
            out.push((node, kind, neighbour, with_mode(Mode { effect, ..mode })));
        }
    }
}
