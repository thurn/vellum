//! Trigger changes must survive both the listener and the definition check.

use super::{card, mutants, unmutated};
use vellum_card::{
    Act, Acts, CastNumber, CounterKind, Dealing, DealtTo, Subject, TriggerEvent, Zone,
};

#[test]
fn alternative_events_survive_the_listener_and_card_checks() {
    for (name, i, event) in [
        (
            "Akroan Skyguard",
            0usize,
            TriggerEvent::CastsFrom(Zone::Graveyard),
        ),
        ("Fleshtaker", 0, TriggerEvent::TappedForMana),
        (
            "Culling Drone",
            0,
            TriggerEvent::DealsDamage {
                dealing: Dealing::Noncombat,
                to: DealtTo::Player,
            },
        ),
        (
            "Speedway Fanatic",
            0,
            TriggerEvent::Acts(Acts::of(Act::Saddles)),
        ),
        ("Ammit Eternal", 0, TriggerEvent::Attacks),
        (
            "Zhalfirin Knight",
            0,
            TriggerEvent::BecomesBlocked { by: None },
        ),
        (
            "Keldon Marauders",
            2,
            TriggerEvent::LastCounterRemoved(CounterKind::PlusOne),
        ),
    ] {
        let def = card(name);
        let original = def.front().abilities[i].trigger().unwrap();
        let node = format!("ability {i}, trigger event");
        assert!(
            mutants(def).iter().any(|m| {
                m.node == node
                    && m.def.front().abilities[i]
                        .trigger()
                        .is_some_and(|t| t.event == event && t.whose == original.whose)
            }),
            "{name}"
        );
    }
}

#[test]
fn an_attached_creature_can_supply_the_defending_player_or_lead_a_battalion() {
    for name in ["Ammit Eternal", "Boros Elite"] {
        assert!(
            mutants(card(name)).iter().any(|m| {
                m.node == "ability 0, trigger subject"
                    && matches!(
                        m.def.front().abilities[0].trigger().unwrap().subject,
                        Subject::AttachedTo
                    )
            }),
            "{name}"
        );
    }
}

#[test]
fn a_fixed_cast_event_still_mutates_its_ordinal() {
    let def = card("Ledger Shredder");
    assert!(!unmutated(def).contains(&"ability 0, trigger: TriggerEvent::Casts".to_owned()));
    assert!(mutants(def).iter().any(|m| {
        m.node == "ability 0, cast number"
            && matches!(
                m.def.front().abilities[0].trigger().unwrap().cast_number,
                Some(CastNumber::InTurn(2))
            )
    }));
}

#[test]
fn keyword_links_fix_only_the_required_trigger_fields() {
    for (name, i, event) in [
        ("Brain Freeze", 1, "Casts"),
        ("Dregscape Zombie", 1, "Step"),
        ("Living End", 2, "LastCounterRemoved"),
        ("Kappa Cannoneer", 0, "BecomesTargetOfSpellOrAbility"),
        ("Sample Collector", 1, "Reflexive"),
        ("Coalition Skyknight", 0, "Reflexive"),
    ] {
        let def = card(name);
        let found = unmutated(def);
        let node = format!("ability {i}, trigger");
        let sites = super::super::sites(def);
        let what = format!("TriggerEvent::{event}");
        assert_eq!(
            sites
                .iter()
                .filter(|s| s.node == node && s.what == what)
                .count(),
            1,
            "{name}"
        );
        assert!(
            !found.contains(&format!("{node}: {what}")),
            "{name}: {found:?}"
        );
        assert!(
            !found.contains(&format!("{node}: Subject::This")),
            "{name}: {found:?}"
        );
        assert!(
            !mutants(def)
                .iter()
                .any(|m| m.node == format!("{node} event")),
            "{name}"
        );
    }
}
