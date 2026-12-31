use super::generate::file;
use super::*;

/// The corpus as committed, each file recorded as read so Ignite reruns these tests when one
/// changes.
fn corpus() -> Vec<Set> {
    let dir = Path::new("engine/crates/vellum_bench/corpus");
    for job in Job::all() {
        let relative = path(dir, job);
        vellum_test_files::read(&relative)
            .unwrap_or_else(|e| panic!("{}: {e}", relative.display()));
    }
    load(&corpus_dir()).unwrap()
}

/// FNV-1a, folding `bytes` into `h`.
fn fold(h: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

const FNV: u64 = 0xcbf2_9ce4_8422_2325;

/// The corpus is the champion benchmark's input: if a file or the decision a position
/// reaches changed, every saved count would silently measure something else. A change to the
/// engine, the cards or the rollout policy that moves a reached state updates this pin on
/// purpose, and the trend's earlier counts are void.
#[test]
fn corpus_never_changes() {
    let pin = |sets: &[Set]| {
        let mut files = FNV;
        let mut states = FNV;
        for set in sets {
            files = fold(files, to_text(&set.file).unwrap().as_bytes());
            for (k, position) in set.file.positions.iter().enumerate() {
                let reached = reach(set.table(k), position).unwrap();
                states = fold(states, &reached.canonical_hash().to_le_bytes());
            }
        }
        (files, states)
    };
    let (commander, two_players): (Vec<Set>, Vec<Set>) = corpus()
        .into_iter()
        .partition(|set| set.job == Job::Commander);
    let (files, states) = pin(&two_players);
    // `Castings`, the ways a spell is cast that the state's hash includes, grew from one byte to
    // two when the number of an added cost got a byte of its own. The positions are the same:
    // with one byte, the states hash to the previous pin.
    assert_eq!(
        (files, states),
        (0x0c4e_123b_158b_c624, 0x1a66_70b1_7156_22a0),
        "the corpus moved: got files {files:#018x}, states {states:#018x}. Repin only after \
         reverting the change on this commit restores the old pins, and name that change here"
    );
    let (files, states) = pin(&commander);
    assert_eq!(
        (files, states),
        (0xe330_a32b_de99_1421, 0x30df_a9a4_777f_e3a4),
        "the Commander corpus moved: got files {files:#018x}, states {states:#018x}"
    );
}

/// Each position stops at a decision of its kind with a real choice, in the seat its kind
/// names: a turn in the active seat, which in a pairing is deck `i`'s, and a reply in another.
#[test]
fn every_position_reaches_its_kind() {
    let sets = corpus();
    let positions: usize = sets.iter().map(|s| s.file.positions.len()).sum();
    assert_eq!(positions, 172);
    for set in &sets {
        for (k, position) in set.file.positions.iter().enumerate() {
            assert_eq!(position.kind, Kind::BOTH[k % 2], "{:?}", set.file.decks);
            assert!(position.turn >= FIRST_TURN);
            let active = Seat::try_new(position.board.active).unwrap();
            if let Some(p) = set.job.pairing() {
                assert_eq!(active, first_deck_seat(p), "{}", file_name(p));
            }
            let t = set.table(k);
            let reached = reach(t, position).unwrap();
            assert!(reached.candidates() >= 2);
            assert_eq!(reached.players_in_game(), u32::from(t.seats()));
            if set.job == Job::Commander {
                assert!(matches!(reached, Reach::Large(_)), "{position:?}");
                assert_eq!(t.seats(), 4);
                assert!(position.turn >= COMMANDER_FIRST_TURN);
                assert_eq!(active.index(), 2 * (k / 2 % 2), "{position:?}");
            }
            assert_eq!(
                reached.seat() == active,
                position.kind == Kind::Turn,
                "{:?} {position:?}",
                set.file.decks
            );
        }
    }
}

/// Two pairings regenerated into a temporary directory are byte for byte the committed files.
#[test]
#[ignore = "plays the champion's games: minutes of CPU"]
fn the_generator_is_deterministic() {
    let dir = std::env::temp_dir().join(format!("lucca-corpus-{}", std::process::id()));
    for p in [0, 9] {
        let out = path(&dir, Job::Pairing(p));
        std::fs::create_dir_all(out.parent().unwrap()).unwrap();
        std::fs::write(&out, to_text(&file(Job::Pairing(p)).unwrap()).unwrap()).unwrap();
        let committed = vellum_test_files::read(path(
            Path::new("engine/crates/vellum_bench/corpus"),
            Job::Pairing(p),
        ))
        .unwrap();
        assert!(
            std::fs::read(&out).unwrap() == committed,
            "{}",
            file_name(p)
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Every benchmarked decision chooses as it always has and spends the same steps: the
/// champion's moves must not change under a speedup, and a count only compares with another of
/// the same work. A change that moves a decision on purpose updates this pin, and the trend's earlier counts are void.
#[test]
fn decisions_never_change() {
    corpus();
    let mut h = FNV;
    let mut steps = 0;
    let fold_in = |w: &Workload, h: &mut u64, steps: &mut u64| {
        for m in measure_set(w, WORK, 1, Some(MINIATURE), &mut || {}) {
            *h = fold(*h, serde_json::to_string(&m.chosen).unwrap().as_bytes());
            *h = fold(*h, &m.work.to_le_bytes());
            *steps += m.work;
        }
    };
    for w in Workload::all() {
        fold_in(&w, &mut h, &mut steps);
    }
    // Effects on equal sets of permanents share one place of the store's table, so a rollout of the
    // Elves mirror that gives its whole team a bonus many times in a turn stays in `Small`. While
    // each effect took a place of its own, in a table of eight, the rollout widened and the
    // decisions folded to 8_300_405_721_509_123_037 over 52,614 steps.
    assert_eq!((h, steps), (804_127_711_739_586_641, 52_247));
    let (mut h, mut steps) = (FNV, 0);
    fold_in(&Workload::new(Job::Commander), &mut h, &mut steps);
    assert_eq!((h, steps), (14_078_683_016_214_956_995, 6_828));
}

/// Games with Eldrazi Spawn tokens and Eldrazi Temple, played by the rollout policy with every
/// reference check at every decision, agree with the references: stacks of Spawn tokens, which
/// the sequence reference once counted as one permanent and the payment's rich path as one
/// source, and an Eldrazi Temple under Yavimaya, Cradle of Growth, whose restricted {C}{C} the
/// prefilter once counted as one mana, and an Ancient Tomb under Yavimaya, whose {C}{C} the
/// payment once made where its plan expected one {C}. Each entry is a pairing's two decks and a
/// seed that reached one of those boards.
#[test]
fn eldrazi_games_agree_with_the_references() {
    use vellum_engine::{Profile, check_references};
    const ELDRAZI: &str = "legacy-eldrazi-aggro";
    for (decks, seed) in [
        (["legacy-deadguy-ale", ELDRAZI], 0),
        ([ELDRAZI, ELDRAZI], 2),
        ([ELDRAZI, "legacy-lands"], 0),
        ([ELDRAZI, "legacy-lands"], 5),
        ([ELDRAZI, "legacy-badgermole-elves"], 2),
    ] {
        let p = PAIRINGS
            .iter()
            .position(|&(i, j)| [DECKS[i], DECKS[j]] == decks)
            .unwrap();
        let t = table(p);
        let policy = RolloutPolicy::new(&t);
        let mut s = State::<Large>::deal(&t, seed, Profile::SMART).unwrap();
        let mut x = Scratch::<Large>::new();
        let mut rng = SplitMix64::new(seed);
        while let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) {
            if let Err(v) = check_references(&s, &t) {
                panic!("pairing {p} seed {seed} turn {}: {v:?}", s.turn().number());
            }
            let mut soft = Softmax {
                rng: &mut rng,
                temperature: ROLLOUT_TEMPERATURE,
            };
            let c = policy.choose_soft(&t, Observation::new(&s, d.decider), &d, &mut soft);
            apply(&mut s, &t, &mut x, &mut Replay, c);
        }
    }
}

/// The corpus's pairings are made of `DECKS`, which is fixed so that the committed corpus stays
/// the champion benchmark's input. It equals the test deck list while that list has these twelve
/// decks. Adding a deck to `TEST_DECKS` fails this test on purpose: the deck joins `DECKS`, the
/// corpus is regenerated with it, and every verifier records a new bar, which a changed pool
/// allows (rule 6 of `count-gate.toml`).
#[test]
fn the_pairings_decks_are_the_test_decks() {
    assert_eq!(DECKS.as_slice(), vellum_cards::decks::TEST_DECKS);
}
