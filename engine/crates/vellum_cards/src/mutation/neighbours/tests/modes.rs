//! A mode has its own targets and instructions, even when two modes use target zero.

use vellum_card::{Filter, Players};

use super::super::Kind;
use super::{card, mutants, unmutated};

/// Heartless Act's two modes each target a creature of their own. Each mode's instruction can
/// name another object in place of its target, and the check accepts the change.
#[test]
fn a_modal_target_has_an_alternative() {
    let def = card("Heartless Act");
    let all = mutants(def);
    for m in 0..2 {
        let node = format!("ability 0, mode {m}");
        assert!(
            all.iter()
                .any(|x| x.node.starts_with(&node) && x.kind == Kind::EffectObjects),
            "{node}"
        );
    }
    let found = unmutated(def);
    assert!(
        !found.iter().any(|line| line.ends_with("Objects::Target")
            || (line.contains(", mode ") && line.contains(": Effect::"))),
        "{found:?}"
    );
}

#[test]
fn a_mode_changes_its_own_target_filter() {
    let def = card("Three Steps Ahead");
    let all = mutants(def);
    let original = def.front().abilities[0].modes().unwrap().modes;
    assert!(all.iter().any(|m| {
        if m.node != "ability 0, mode 1, target 0 filter" || m.kind != Kind::TargetFilter {
            return false;
        }
        let modes = m.def.front().abilities[0].modes().unwrap().modes;
        modes[0].targets == original[0].targets
            && modes[1].targets[0].filter != original[1].targets[0].filter
            && matches!(
                modes[1].targets[0].filter,
                Filter::All([_, Filter::Whose(Players::EachOpponent)])
            )
    }));
    let missing = unmutated(def);
    assert!(
        !missing
            .iter()
            .any(|s| s.starts_with("ability 0, mode 1, target")
                || s.ends_with("Players::You")
                || s.ends_with("Filter::All")),
        "{missing:?}"
    );
}

#[test]
fn a_mode_changes_each_step_of_a_sequence() {
    let def = card("Abzan Charm");
    let all = mutants(def);
    for step in 0..2 {
        let node = format!("ability 0, mode 1, step {step}");
        for kind in [Kind::Amount, Kind::EffectPlayers] {
            assert!(
                all.iter().any(|m| m.node == node && m.kind == kind),
                "{node} {kind:?}"
            );
        }
    }
    let missing = unmutated(def);
    assert!(
        !missing.iter().any(|s| s.starts_with("ability 0, mode 1")
            || s.ends_with("Filter::Types")
            || s.ends_with("Filter::All")),
        "{missing:?}"
    );
}

#[test]
fn every_modal_mutant_passes_the_definition_check() {
    for &def in crate::CARDS.cards() {
        if def
            .faces
            .iter()
            .flat_map(|f| f.abilities.iter().chain(f.grants))
            .any(|a| a.modes().is_some())
        {
            for m in mutants(def) {
                assert!(
                    m.def.check().is_ok(),
                    "{}: {} {}",
                    def.name,
                    m.node,
                    m.neighbour
                );
            }
        }
    }
}

#[test]
fn each_damage_mode_can_hit_a_creature_that_survives() {
    let def = card("Thunder Magic");
    let report =
        crate::mutation::generated(def, crate::derive::of_card(def), &crate::crew::Crew::new(1));
    assert!(report.survivors.is_empty(), "{:?}", report.survivors);
    let all = mutants(def);
    for i in 0..3 {
        let node = format!("ability 0, mode {i}");
        assert!(all.iter().any(|m| m.node == node && m.kind == Kind::Amount));
    }
}

/// These operands occur below an instruction, or on the target used by
/// one mode. An alternative for the parent alone cannot cover them.
#[test]
fn nested_mode_operands_have_their_own_neighbours() {
    for name in [
        "Kozilek's Command",
        "Hydroblast",
        "Sheoldred's Edict",
        "Tooth and Nail",
        "Ransom Note",
    ] {
        let gaps = unmutated(card(name));
        assert!(
            !gaps.iter().any(|s| s.contains(", mode ")),
            "{name}: {gaps:?}"
        );
    }
}
