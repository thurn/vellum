//! A window stands alone, even when the pool game had a different active player.

use std::process::Command;

use vellum_cards::{CARDS, names, windows};
use vellum_engine::state::{CounterKind, Duration};
use vellum_engine::{TurnStep, rederive};
use vellum_scenario::{Counters, P0, P1, Permanent, Scenario, position};

#[test]
fn window_projects_the_active_players_position() {
    const BEAR: Permanent = Permanent::new(names::GRIZZLY_BEARS)
        .tapped()
        .counters(CounterKind::PlusOne, 2);
    const SOLDIER: Permanent = Permanent::token("Soldier Token");
    const RONA: Permanent = Permanent::new(names::RONA_HERALD_OF_INVASION).transformed();
    const POISON: Counters = Counters {
        kind: CounterKind::Poison,
        count: 3,
    };
    const LIBRARY: &[&str] = &[
        names::RAISE_THE_ALARM,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::PLAINS,
        names::SWAMP,
    ];
    let start = Scenario::new("projection")
        .at(6, P1, TurnStep::PostcombatMain)
        .life(P0, 17)
        .life(P1, 8)
        .player_counters(P1, &[POISON])
        .hand(P1, &[names::MOUNTAIN])
        .graveyard(P0, &[names::FOREST, names::LIGHTNING_BOLT])
        .exile(P1, &[names::SHOCK])
        .library(P1, LIBRARY)
        .permanents(
            P1,
            const { &[BEAR, SOLDIER, RONA, Permanent::new(names::HOLY_STRENGTH)] },
        )
        .battlefield(P0, &[names::GIANT_SPIDER]);
    let (table, mut state) = position(&CARDS, &start).unwrap();
    let spider = state.battlefield()[0];
    let bear = state.battlefield()[1];
    state
        .become_copy(
            &table,
            state.card_really_is(spider),
            state.permanent_at(spider).unwrap(),
            state.copiable(bear),
            Duration::Indefinite,
        )
        .unwrap();
    rederive(&mut state, &table).unwrap();
    let projected = windows::project(&table, &state, 42).unwrap();
    let setup = projected.setup;
    assert_eq!(projected.name, "Window 42");
    assert_eq!(
        (setup.turn, setup.active, setup.step),
        (3, P0, TurnStep::PrecombatMain)
    );
    let active = setup.players[0];
    assert_eq!(active.life, 8);
    assert_eq!(active.counters, &[POISON]);
    assert_eq!(active.hand, &[names::MOUNTAIN]);
    assert_eq!(active.permanents, &[BEAR, SOLDIER, RONA]);
    assert_eq!(active.exile, &[names::SHOCK]);
    assert_eq!(active.library, &LIBRARY[..10]);
    assert_eq!(setup.players[1].life, 17);
    assert_eq!(
        setup.players[1].graveyard,
        &[names::FOREST, names::LIGHTNING_BOLT]
    );
    assert!(setup.players[1].permanents.is_empty());
    position(&CARDS, &projected).unwrap();
}

#[test]
fn windows_skip_land_only_positions() {
    let (table, mut state) =
        position(&CARDS, &Scenario::new("").battlefield(P0, &[names::ISLAND])).unwrap();
    rederive(&mut state, &table).unwrap();
    assert!(windows::project(&table, &state, 0).is_none());
}

#[test]
fn windows_replay_from_their_seed() {
    let scenarios = windows::scenarios(100, 0);
    assert!(
        scenarios.len() >= 40,
        "only {} of 100 seeds gave a window",
        scenarios.len()
    );
    for scenario in &scenarios {
        assert!(scenario.setup.seed < 100);
        assert!((3..=6).contains(&scenario.actions.len()));
    }
    let first = scenarios.last().unwrap();
    let seed = first.setup.seed;
    let again = windows::scenarios(1, seed);
    assert_eq!(again.len(), 1);
    assert_eq!(first.setup, again[0].setup);
    assert_eq!(first.actions, again[0].actions);

    let cards = std::env::temp_dir().join(format!("vellum-windows-{}", std::process::id()));
    std::fs::write(&cards, "Generated\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vellum_scenario"))
        .args(["dump", "--cards"])
        .arg(&cards)
        .args([
            "--checkpoints",
            "--windows",
            "1",
            "--seed",
            &seed.to_string(),
        ])
        .output()
        .unwrap();
    std::fs::remove_file(cards).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let entry: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(entry["card"], "Generated");
    assert_eq!(entry["name"], format!("Window {seed}"));
}
