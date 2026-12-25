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
        ("Sanguine Bond", 0, TriggerEvent::LosesLife),
        ("Marauding Mako", 0, TriggerEvent::GainsLife),
        (
            "Shark Typhoon",
            2,
            TriggerEvent::PutIntoGraveyard {
                from: Some(Zone::Library),
            },
        ),
        (
            "Terminus",
            1,
            TriggerEvent::PutIntoGraveyard {
                from: Some(Zone::Hand),
            },
        ),
        (
            "Emrakul, the Aeons Torn",
            3,
            TriggerEvent::BecomesBlocked { by: None },
        ),
        (
            "Culling Drone",
            0,
            TriggerEvent::DealsDamage {
                dealing: Dealing::Noncombat,
                to: DealtTo::Player,
                at_least: None,
                exactly_toughness: false,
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
    // Any single-creature block trigger now records the defending player (CR 508.5a), so
    // Ammit Eternal mutates to `Subject::A(Filter::Any)` rather than falling back to
    // `Subject::AttachedTo`. Battalion (`AttacksWithOther`) still requires `AttachedTo`.
    assert!(
        mutants(card("Ammit Eternal")).iter().any(|m| {
            m.node == "ability 0, trigger subject"
                && matches!(
                    m.def.front().abilities[0].trigger().unwrap().subject,
                    Subject::A(vellum_card::Filter::Any)
                )
        }),
        "Ammit Eternal"
    );
    assert!(
        mutants(card("Boros Elite")).iter().any(|m| {
            m.node == "ability 0, trigger subject"
                && matches!(
                    m.def.front().abilities[0].trigger().unwrap().subject,
                    Subject::AttachedTo
                )
        }),
        "Boros Elite"
    );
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

#[test]
fn attacks_can_require_another_attacker_without_losing_the_combat_role() {
    for name in ["Deputized Protester", "Grenzo's Cutthroat"] {
        let def = card(name);
        let original = def.front().abilities[0].trigger().unwrap();
        assert!(
            mutants(def).iter().any(|m| {
                let ability = &m.def.front().abilities[0];
                m.node == "ability 0, trigger event"
                    && ability.trigger().is_some_and(|t| {
                        t.event == original.event
                            && t.whose == original.whose
                            && matches!(t.subject, Subject::This)
                    })
                    && ability.condition_at_trigger_only()
                    && ability.condition().is_some()
            }),
            "{name}"
        );
        assert!(
            !unmutated(def)
                .iter()
                .any(|line| line.ends_with("TriggerEvent::Attacks")
                    || line.ends_with("Amount::PlayersAttacked")),
            "{name}"
        );
    }
}
