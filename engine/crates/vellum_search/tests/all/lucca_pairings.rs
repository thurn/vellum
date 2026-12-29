//! Every pairing of the eight Lucca decks, mirrors included, plays to the end in seeded games and
//! in best-of-three matches with sideboards.

use vellum_cards::CARDS;
use vellum_engine::{
    Format, GameTable, Large, Outcome, Profile, Scratch, Seat, StallReason, State,
};
use vellum_search::GreedyAgent;

use crate::common::play;

const KEYS: [&str; 8] = [
    "dimir-hogaak",
    "legacy-omni-aluren",
    "legacy-jeskai-control",
    "legacy-deadguy-ale",
    "legacy-eldrazi-aggro",
    "legacy-lands",
    "legacy-badgermole-elves",
    "legacy-doomsday",
];

/// A game that reaches this turn without ending is a stall: a Legacy game between these decks
/// ends far sooner, or is drawn by the engine's own rules.
const TURN_CAP: u16 = 60;

/// The 36 unordered pairs of the eight decks, each deck with itself included.
fn pairings() -> Vec<(usize, usize)> {
    (0..KEYS.len())
        .flat_map(|a| (a..KEYS.len()).map(move |b| (a, b)))
        .collect()
}

fn play_seeded_game(table: &GameTable, seed: u64, label: &str) -> Outcome {
    let mut state = State::<Large>::deal(table, seed, Profile::SMART).unwrap();
    let outcome = play(
        table,
        &mut state,
        &mut Scratch::new(),
        &mut [Seat::P0, Seat::P1].map(|_| GreedyAgent::new(table)),
        |state, decision| {
            assert!(!decision.is_empty(), "{label} seed {seed}: no legal choice");
            assert!(
                state.turn().number() <= TURN_CAP,
                "{label} seed {seed}: passed turn {TURN_CAP}"
            );
            state.check_invariants(table).unwrap();
        },
    );
    // `DecisionsPerTurn` is the engine ending a loop that the cheap agent keeps choosing: with
    // Aluren in play it recasts a free creature that returns to its hand, scrying each time,
    // and a player may repeat an optional loop (CR 104.4b ends only a loop that no player can
    // stop). That ends the game on the engine's budget; any other stall is a bug.
    assert!(
        matches!(
            outcome,
            Outcome::Win(_) | Outcome::Draw | Outcome::Stalled(StallReason::DecisionsPerTurn)
        ),
        "{label} seed {seed}: {outcome:?}"
    );
    outcome
}

fn table_for(a: &str, b: &str) -> GameTable {
    let [a, b] = [a, b].map(|key| vellum_card_names::decks::named(key).unwrap());
    GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [a.list, b.list],
        [a.sideboard, b.sideboard],
    )
    .unwrap()
}

#[test]
fn every_lucca_pairing_finishes_a_seeded_game() {
    for (n, (a, b)) in pairings().into_iter().enumerate() {
        let label = format!("{} vs {}", KEYS[a], KEYS[b]);
        play_seeded_game(&table_for(KEYS[a], KEYS[b]), 900 + n as u64, &label);
    }
}

#[test]
fn sampled_lucca_pairings_finish_a_best_of_three() {
    // Every fourth pairing, which covers mirrors and cross matchups of most decks.
    for (n, (a, b)) in pairings().into_iter().enumerate().step_by(4) {
        let label = format!("match {} vs {}", KEYS[a], KEYS[b]);
        let table = table_for(KEYS[a], KEYS[b]);
        let mut wins = [0; 2];
        for round in 0..3u64 {
            let seed = 1_000 + 3 * n as u64 + round;
            if let Outcome::Win(seat) = play_seeded_game(&table, seed, &label) {
                wins[seat.index()] += 1;
                if wins[seat.index()] == 2 {
                    break;
                }
            }
        }
    }
}

#[test]
fn best_of_three_strategy_swaps_for_the_registered_threats() {
    use vellum_card_names::names;
    use vellum_search::recommend_sideboard;

    let main = [
        (28, names::PLAINS),
        (28, names::ISLAND),
        (2, names::SPELL_PIERCE),
        (2, names::SWORDS_TO_PLOWSHARES),
    ];
    let side = [(2, names::SPELL_PIERCE), (2, names::SWORDS_TO_PLOWSHARES)];
    for (land, threat, better, worse) in [
        (
            names::FOREST,
            names::GRIZZLY_BEARS,
            names::SWORDS_TO_PLOWSHARES,
            names::SPELL_PIERCE,
        ),
        (
            names::ISLAND,
            names::PONDER,
            names::SPELL_PIERCE,
            names::SWORDS_TO_PLOWSHARES,
        ),
    ] {
        let their_main = [(56, land), (4, threat)];
        let table = GameTable::with_sideboards(
            Format::CONSTRUCTED,
            &CARDS,
            [&main, &their_main],
            [&side, &[]],
        )
        .unwrap();
        let recommend = || recommend_sideboard(&table, Seat::P0, &mut |main| Some(main.to_vec()));
        let proposed = recommend().unwrap();
        assert_eq!(recommend(), Some(proposed.clone()));
        assert!(proposed.contains(&(4, better)));
        assert!(!proposed.iter().any(|&(_, card)| card == worse));
        assert!(proposed.contains(&(28, names::PLAINS)));
        assert!(proposed.contains(&(28, names::ISLAND)));
    }
}

#[test]
fn best_of_three_strategy_leaves_empty_and_rejected_sideboards_alone() {
    use vellum_card_names::names;
    use vellum_search::recommend_sideboard;

    let table = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [&[(60, names::PLAINS)], &[(60, names::ISLAND)]],
    )
    .unwrap();
    assert!(
        recommend_sideboard::<()>(&table, Seat::P0, &mut |_| {
            panic!("an empty sideboard has no swaps")
        })
        .is_none()
    );
    let table = table_for("legacy-jeskai-control", "legacy-badgermole-elves");
    assert!(recommend_sideboard::<()>(&table, Seat::P0, &mut |_| None).is_none());
}

#[test]
fn best_of_three_strategy_does_not_add_an_off_color_answer() {
    use vellum_card_names::names;
    use vellum_search::recommend_sideboard;

    let table = GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [
            &[
                (58, names::PLAINS),
                (1, names::SPELL_PIERCE),
                (1, names::SAVANNAH_LIONS),
            ],
            &[(56, names::FOREST), (4, names::GRIZZLY_BEARS)],
        ],
        [
            &[(1, names::DOOM_BLADE), (1, names::SWORDS_TO_PLOWSHARES)],
            &[],
        ],
    )
    .unwrap();
    let proposed = recommend_sideboard(&table, Seat::P0, &mut |main| Some(main.to_vec())).unwrap();
    assert!(proposed.contains(&(1, names::SWORDS_TO_PLOWSHARES)));
    assert!(proposed.contains(&(1, names::SAVANNAH_LIONS)));
    assert!(
        !proposed
            .iter()
            .any(|&(_, name)| name == names::SPELL_PIERCE || name == names::DOOM_BLADE)
    );
}

#[test]
fn best_of_three_strategy_counts_the_opposing_player_as_a_target() {
    use vellum_card_names::names;
    use vellum_search::recommend_sideboard;

    let table = GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [
            &[
                (29, names::PLAINS),
                (30, names::MOUNTAIN),
                (1, names::SWORDS_TO_PLOWSHARES),
            ],
            &[(56, names::ISLAND), (4, names::PONDER)],
        ],
        [&[(1, names::LIGHTNING_BOLT)], &[]],
    )
    .unwrap();
    let proposed = recommend_sideboard(&table, Seat::P0, &mut |main| Some(main.to_vec())).unwrap();
    assert!(proposed.contains(&(1, names::LIGHTNING_BOLT)));
    assert!(
        !proposed
            .iter()
            .any(|&(_, name)| name == names::SWORDS_TO_PLOWSHARES)
    );
}
