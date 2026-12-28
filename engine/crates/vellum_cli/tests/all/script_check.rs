use std::collections::BTreeMap;

use vellum_card_names::names::{ISLAND, MANA_CRYPT, TUNDRA};
use vellum_cli::Catalog;
use vellum_cli::script_check::moments;
use vellum_cli::specs::{self, View};
use vellum_scenario::{Action, P0, Scenario};
use vellum_session::protocol::ViewDigest;

use crate::common::TEST;

const BROKEN: &str = "Script check with injected panic";
const CRYPT_SCENARIOS: &[Scenario] = &[
    Scenario::new(BROKEN)
        .hand(P0, &[MANA_CRYPT, ISLAND])
        .actions(&[Action::cast(P0, MANA_CRYPT)]),
    Scenario::new("Script check without a panic")
        .hand(P0, &[MANA_CRYPT, ISLAND])
        .actions(&[Action::cast(P0, MANA_CRYPT)]),
];
const TUNDRA_SCENARIOS: &[Scenario] = &[Scenario::new("Script check on another card")
    .hand(P0, &[TUNDRA, MANA_CRYPT])
    .actions(&[Action::PlayLand {
        player: P0,
        card: TUNDRA,
    }])];

static CATALOG: Catalog = Catalog {
    scenarios: || &[(MANA_CRYPT, CRYPT_SCENARIOS), (TUNDRA, TUNDRA_SCENARIOS)],
    ..TEST
};

/// Two scenarios with one position and the same actions are one play under two names, so each
/// candidate of the second takes the result of the first's. A scenario with another action is
/// played itself.
#[test]
fn a_repeated_play_is_played_once() {
    const TWICE: &[Scenario] = &[
        Scenario::new("First")
            .hand(P0, &[MANA_CRYPT, ISLAND])
            .actions(&[Action::cast(P0, MANA_CRYPT)]),
        Scenario::new("Second")
            .hand(P0, &[MANA_CRYPT, ISLAND])
            .actions(&[Action::cast(P0, MANA_CRYPT)]),
        Scenario::new("Third")
            .hand(P0, &[MANA_CRYPT, ISLAND])
            .actions(&[Action::PlayLand {
                player: P0,
                card: ISLAND,
            }]),
    ];
    static REPEATS: Catalog = Catalog {
        scenarios: || &[(MANA_CRYPT, TWICE)],
        ..TEST
    };
    let fresh = specs::fresh(&REPEATS, &[MANA_CRYPT]);
    let played = fresh[0].played();
    for view in View::ALL {
        let of = |name: &str| {
            played
                .iter()
                .find(|p| p.name == name && p.view == view)
                .unwrap()
        };
        let [first, second, third] = ["first", "second", "third"].map(of);
        assert!(first.seconds > 0.0 && third.seconds > 0.0);
        assert!(second.seconds == 0.0, "the second scenario was played");
        assert_eq!(first.digest, second.digest);
        assert_ne!(first.digest, third.digest);
    }
}

/// A moment whose session panics fails its own checks, from each seat, with the panic; the
/// card's other moments and another card's pass.
#[test]
fn a_failing_moment_fails_only_its_own_checks() {
    let fresh = specs::fresh(&CATALOG, &[MANA_CRYPT, TUNDRA]);
    let chosen: Vec<_> = fresh.iter().collect();
    let mut checks = BTreeMap::new();
    specs::FAULTS.lock().unwrap().push(BROKEN);
    moments(&chosen, &[], &mut checks);
    specs::FAULTS.lock().unwrap().clear();

    let broken = "mana-crypt/script-check-with-injected-panic";
    for view in View::ALL {
        let seat = view.name();
        let played = fresh[0]
            .played()
            .iter()
            .find(|p| p.name == "script-check-with-injected-panic" && p.view == view)
            .unwrap();
        let why = played.panic.as_deref().unwrap();
        assert_eq!(
            checks[&format!("{broken}/{seat}")].failure.as_deref(),
            Some(why)
        );
        let mut digest = ViewDigest::default();
        digest.add(format!("panicked: {why}").as_bytes());
        assert_eq!(played.digest, digest.finish());
        for moment in [
            broken,
            "mana-crypt/script-check-without-a-panic",
            "tundra/script-check-on-another-card",
        ] {
            let id = format!("{moment}/{seat}");
            assert!(checks.contains_key(&id), "missing {id}");
        }
    }
    for (id, check) in checks {
        if id.starts_with(broken) {
            let why = check.failure.as_deref().unwrap_or_default();
            assert!(why.contains("a fault injected into"), "{id}: {why:?}");
        } else {
            assert!(check.failure.is_none(), "{id} failed: {:?}", check.failure);
        }
    }
}

/// Trying to play a land missing from the hand ends the script without a
/// panic. Neither seat gets a check, and only the failure is hashed.
#[test]
fn an_unplayable_action_records_only_the_failure() {
    const MISSING: &[Scenario] = &[Scenario::new("Missing land").actions(&[Action::PlayLand {
        player: P0,
        card: TUNDRA,
    }])];
    static MISSING_LAND: Catalog = Catalog {
        scenarios: || &[(TUNDRA, MISSING)],
        ..TEST
    };
    let fresh = specs::fresh(&MISSING_LAND, &[TUNDRA]);
    let mut checks = BTreeMap::new();
    moments(&[&fresh[0]], &[], &mut checks);
    let generated = fresh[0].generated.get().unwrap();
    let (_, why) = generated
        .dropped
        .iter()
        .find(|(name, _)| name == "missing-land")
        .unwrap();
    let mut digest = ViewDigest::default();
    digest.add(format!("failed: {why}").as_bytes());
    for view in View::ALL {
        let played = generated
            .played
            .iter()
            .find(|p| p.name == "missing-land" && p.view == view)
            .unwrap();
        assert!(played.panic.is_none());
        assert_eq!(played.digest, digest.finish());
        assert!(!checks.contains_key(&format!("tundra/missing-land/{}", view.name())));
    }
}

/// Both activated cards (with follow-ons) and non-activated cards produce ordered checks
/// whose seat digests match each candidate's recorded play without panics.
#[test]
fn activated_and_nonactivated_cards_produce_matching_seat_checks() {
    use vellum_card_names::names::{ARCBOUND_RAVAGER, COUNTERSPELL};

    let fresh = specs::fresh(&TEST, &[ARCBOUND_RAVAGER, COUNTERSPELL]);
    let chosen: Vec<_> = fresh.iter().collect();
    let mut checks = BTreeMap::new();
    moments(&chosen, &[], &mut checks);

    for spec in &fresh {
        let generated = spec.generated.get().unwrap();
        assert!(!generated.moments.is_empty(), "{}", spec.card);
        for moment in &generated.moments {
            for view in View::ALL {
                let id = format!("{}/{}/{}", spec.slug, moment.name, view.name());
                let check = checks
                    .get(&id)
                    .unwrap_or_else(|| panic!("missing check {id}"));
                assert!(check.failure.is_none(), "{id} failed: {:?}", check.failure);
                let played = generated
                    .played
                    .iter()
                    .find(|p| p.name == moment.name && p.view == view)
                    .unwrap_or_else(|| panic!("missing played entry for {id}"));
                assert!(played.panic.is_none(), "{id} panicked: {:?}", played.panic);
                assert_ne!(played.digest, 0, "digest missing for {id}");
            }
        }
    }

    let ravager = &fresh[0];
    assert!(
        ravager
            .generated
            .get()
            .unwrap()
            .moments
            .iter()
            .any(|m| m.name.ends_with("-pass") || m.name.ends_with("-next-turn")),
        "expected activated card follow-on moments"
    );
}

/// A setup error belongs to every cut of that scenario, even when a playable
/// scenario with the same action follows it.
#[test]
fn failed_setups_keep_both_seat_digests_and_the_next_scenario() {
    const LAND: &[Action] = &[Action::PlayLand {
        player: P0,
        card: TUNDRA,
    }];
    const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bad setup")
            .command_zone(P0, &[TUNDRA])
            .actions(LAND),
        Scenario::new("Valid setup")
            .hand(P0, &[TUNDRA])
            .actions(LAND),
    ];
    let Err(failure) = vellum_scenario::position(TEST.cards, &SCENARIOS[0]) else {
        panic!("the command zone requires a Commander game");
    };
    let mut digest = ViewDigest::default();
    digest.add(format!("failed: {failure}").as_bytes());
    let def = TEST.cards.get(TUNDRA).unwrap();

    let first = specs::auto::generate(&TEST, def, SCENARIOS);
    let second = specs::auto::generate(&TEST, def, SCENARIOS);
    assert_same_discovery(&first, &second);
    for name in ["bad-setup", "bad-setup-0"] {
        assert!(
            first
                .dropped
                .contains(&(name.to_owned(), failure.to_string()))
        );
        for view in View::ALL {
            let play = first
                .played
                .iter()
                .find(|p| p.name == name && p.view == view)
                .unwrap();
            assert_eq!(play.digest, digest.finish());
            assert!(play.panic.is_none());
        }
    }
    assert!(first.moments.iter().any(|m| m.name == "valid-setup"));
}

/// The order of the retained moments and of every attempted play matters.
/// The elapsed time of a play can vary between runs.
pub(super) fn assert_same_discovery(
    first: &specs::auto::Generated,
    second: &specs::auto::Generated,
) {
    let order = |g: &specs::auto::Generated| {
        g.moments
            .iter()
            .map(|m| (m.group, m.name, m.title, m.recorded))
            .collect::<Vec<_>>()
    };
    assert_eq!(order(first), order(second));
    assert_eq!(first.dropped, second.dropped);
    assert_eq!(first.played.len(), second.played.len());
    for (a, b) in first.played.iter().zip(&second.played) {
        assert_eq!(
            (&a.name, a.view, a.digest, &a.panic),
            (&b.name, b.view, b.digest, &b.panic)
        );
    }
}

/// Each Felidar Guardian may exile the other, which returns and may do the same. Its controller says
/// yes each time, with no scripted answer left, so the game never leaves the turn while the
/// recording waits for the next one. The mana comes from artifacts that are sacrificed for it, so
/// that a Guardian has nothing else to exile.
#[test]
fn a_decision_stall_fails_one_card_once() {
    use vellum_card_names::names::{FELIDAR_GUARDIAN, LOTUS_PETAL};
    use vellum_engine::TurnStep;

    const LOOP: &[Scenario] = &[Scenario::new("Two guardians")
        .hand(P0, &[FELIDAR_GUARDIAN])
        .battlefield(
            P0,
            &[
                FELIDAR_GUARDIAN,
                LOTUS_PETAL,
                LOTUS_PETAL,
                LOTUS_PETAL,
                LOTUS_PETAL,
            ],
        )
        .actions(&[
            Action::cast(P0, FELIDAR_GUARDIAN),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
        ])];
    static BATCH: Catalog = Catalog {
        scenarios: || &[(FELIDAR_GUARDIAN, LOOP), (TUNDRA, TUNDRA_SCENARIOS)],
        ..TEST
    };
    let fresh = specs::fresh(&BATCH, &[FELIDAR_GUARDIAN, TUNDRA]);
    let mut checks = BTreeMap::new();
    moments(&fresh.iter().collect::<Vec<_>>(), &[], &mut checks);
    let failures: Vec<_> = checks
        .iter()
        .filter_map(|(id, c)| Some((id.as_str(), c.failure.as_deref()?)))
        .collect();
    assert_eq!(
        failures,
        [("felidar-guardian/two-guardians/yours", "decisionsPerTurn")],
        "dropped: {:?}",
        fresh[0].generated.get().unwrap().dropped
    );
    assert!(fresh[0].moments().is_empty());
    assert_eq!(fresh[0].played().len(), 1);
    for view in View::ALL {
        assert!(checks.contains_key(&format!(
            "tundra/script-check-on-another-card/{}",
            view.name()
        )));
    }
}

/// Chain of Acid destroys nothing indestructible, so its target survives every copy and each copy
/// offers another. With no scripted answer left the caster takes one copy and stops there, so the
/// recording reaches the next turn.
#[test]
fn a_spell_that_offers_a_copy_of_itself_is_copied_once() {
    use vellum_card_names::names::{CHAIN_OF_ACID, DARKSTEEL_CITADEL, LLANOWAR_ELVES};
    use vellum_engine::TurnStep;

    const COPIES: &[Scenario] = &[Scenario::new("Indestructible target")
        .hand(P0, &[CHAIN_OF_ACID])
        .battlefield(
            P0,
            &[
                DARKSTEEL_CITADEL,
                LLANOWAR_ELVES,
                LLANOWAR_ELVES,
                LLANOWAR_ELVES,
            ],
        )
        .actions(&[
            Action::cast(P0, CHAIN_OF_ACID),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
        ])];
    let def = TEST.cards.get(CHAIN_OF_ACID).unwrap();
    let generated = specs::auto::generate(&TEST, def, COPIES);
    assert!(generated.played.iter().all(|p| p.panic.is_none()));
    let kept = (generated.moments.iter()).any(|m| m.name == "indestructible-target");
    assert!(kept, "dropped: {:?}", generated.dropped);
}
