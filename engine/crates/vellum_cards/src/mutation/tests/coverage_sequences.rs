//! Focused regressions for generated scenarios exercising recipients, conditional sequences,
//! payable `Unless` branches, untap sequences, flicker return controllers, and storm copies.

use super::coverage::{assert_no_generated_survivors, generated_for};
use super::neighbours::Kind;
use super::{Seen, expected, killed_as, mutants};
use crate::CARDS;

#[test]
fn generated_recipients_unless_untap_and_sequence_regressions() {
    assert_no_generated_survivors(&[
        // Payable `Unless` counterspells distinguish dropping the unless and swapping the payer.
        ("Mana Tithe", Kind::Unless),
        ("Mana Tithe", Kind::EffectPlayers),
        ("Force Spike", Kind::Unless),
        ("Force Spike", Kind::EffectPlayers),
        // Untap sequences with tapped creatures distinguish dropping the untap or swapping targets.
        ("Arachnoid Adaptation", Kind::SequenceStep),
        ("Arachnoid Adaptation", Kind::EffectObjects),
        ("Escape from Orthanc", Kind::SequenceStep),
        ("Escape from Orthanc", Kind::EffectObjects),
        ("Hyrax Tower Scout", Kind::EffectObjects),
        // Stolen permanents distinguish owner vs controller return on flicker effects.
        ("Flicker of Fate", Kind::PutController),
        ("Flicker of Fate", Kind::SequenceStep),
        // Storm copies distinguish `new_targets` and copied object.
        ("Brain Freeze", Kind::CopyTargets),
        ("Brain Freeze", Kind::EffectObjects),
        // Optional effects distinguish removing `May`.
        ("Trinket Mage", Kind::May),
    ]);

    for (card, kind, node) in [
        ("Mana Tithe", Kind::Unless, "ability 0"),
        ("Force Spike", Kind::EffectPlayers, "ability 0"),
        ("Arachnoid Adaptation", Kind::SequenceStep, "ability 0"),
        ("Flicker of Fate", Kind::PutController, "ability 0, step 1"),
        ("Brain Freeze", Kind::CopyTargets, "ability 1"),
    ] {
        let def = CARDS.get(card).expect("regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node == node)
        {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {kind:?} survived under Seen::ByOracles: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: no {kind:?} mutant at {node}");
    }
}
