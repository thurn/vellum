//! Random four-seat Commander games over the test-bed decks and the keystone pool: fuzzing
//! with the invariants and reference checks after every decision. `VELLUM_FUZZ_GAMES=<n>` plays
//! more games from the seed `VELLUM_FUZZ_FIRST_SEED` names (0 if unset); `just fuzz <n>` does
//! that in an optimized build that keeps debug assertions on.

use std::collections::{BTreeMap, HashMap};

use crate::common::{COMMANDER_FORMAT, GameSeed, agents_for, games, play_seats, seeds};
use vellum_card_names::decks::{COMMANDER_DECKS, named};
use vellum_cards::decks::pool_deck;
use vellum_cards::{CARDS, names};
use vellum_engine::card::{ManaColor, Purpose};
use vellum_engine::event::Sink;
use vellum_engine::{
    Choice, Decision, DecisionKind, Decklist, GameTable, Large, Observation, Opt, Outcome, Profile,
    Replay, SameState, Scratch, Seat, StallReason, State, Step, TurnStep, Zone, apply,
    compute_decision, concede, next, rederive,
};
use vellum_test_files::overlong::out_of_time;

const SEATS: usize = 4;

const COMMANDERS: [&str; SEATS] = [
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
    names::GRISELBRAND,
];

/// Builds a four-seat Commander table for `seed`, alternating between the four prebuilt
/// Commander test-bed decks (with seats rotated by seed) and four-seat `pool_deck` decks led by
/// the same four commanders.
fn commander_table(seed: u64) -> GameTable {
    let shift = usize::try_from(seed % SEATS as u64).expect("seat offset");
    if seed.is_multiple_of(2) {
        let decks: Vec<_> = (0..SEATS)
            .map(|i| {
                let key = COMMANDER_DECKS[(i + shift) % COMMANDER_DECKS.len()];
                let deck = named(key).expect("commander test-bed deck");
                (deck.list, [(1u8, deck.commanders[0])])
            })
            .collect();
        let lists: Vec<&Decklist> = decks.iter().map(|(list, _)| *list).collect();
        let leaders: Vec<&Decklist> = decks.iter().map(|(_, leader)| leader.as_slice()).collect();
        GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leaders, &[])
            .expect("prebuilt commander table")
    } else {
        let decks: Vec<_> = (0..SEATS)
            .map(|i| {
                let deck_seed = seed.wrapping_add((i as u64) << 32);
                let commander = COMMANDERS[(i + shift) % COMMANDERS.len()];
                (pool_deck(deck_seed), [(1u8, commander)])
            })
            .collect();
        let lists: Vec<&Decklist> = decks.iter().map(|(list, _)| list.as_slice()).collect();
        let leaders: Vec<&Decklist> = decks.iter().map(|(_, leader)| leader.as_slice()).collect();
        GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leaders, &[])
            .expect("pool commander table")
    }
}

/// Plays a four-seat Commander game from `seed` in [`Large`] under `Profile::EXACT` on even
/// seeds and `Profile::SMART` on odd ones, checking `SameState`, non-empty decisions, and
/// `check_references` at every decision. Debug assertions check engine invariants every step.
fn fuzz_commander(
    t: &GameTable,
    seed: u64,
    kinds: &mut HashMap<String, u64>,
    mut extra: impl FnMut(&State<Large>, &Decision<Large>),
) -> (Outcome, Option<vellum_engine::fixed::Full>) {
    let _game = GameSeed::new(seed);
    let profile = if seed.is_multiple_of(2) {
        Profile::EXACT
    } else {
        Profile::SMART
    };
    let mut s = State::<Large>::deal(t, seed, profile).expect("deal four-seat commander game");
    let mut x = Scratch::<Large>::new();
    let mut same_state = SameState::default();
    let mut players = agents_for(seed, SEATS);
    let outcome = play_seats(t, &mut s, &mut x, &mut players, |s, d| {
        if let Err(count) = same_state.observe(s.canonical_hash()) {
            panic!(
                "commander::commander_games_keep_the_invariants, seed {seed}: {count} consecutive decisions left the state unchanged\n\
                 repeat: VELLUM_FUZZ_FIRST_SEED={seed} VELLUM_FUZZ_GAMES=1 cargo test -p vellum_search --test all commander::commander_games_keep_the_invariants -- --exact --ignored"
            );
        }
        *kinds.entry(format!("{:?}", d.kind)).or_default() += 1;
        assert!(!d.is_empty(), "seed {seed}: {d:?}");
        if let Err(v) = vellum_engine::check_references(s, t) {
            panic!("seed {seed}: a reference: {v:?}");
        }
        extra(s, d);
    });
    (outcome, x.capacity_stall())
}

/// Plays `games(8)` seeded four-seat Commander games in [`Large`], alternating between the
/// prebuilt test-bed decks and `pool_deck` decks and between `Profile::EXACT` and
/// `Profile::SMART`. The nightly `fuzz` check and `just fuzz` run it at length.
#[test]
#[ignore = "random four-seat Commander games: `just fuzz` plays them"]
fn commander_games_keep_the_invariants() {
    let n = games(8);
    let mut stalls = Vec::new();
    let mut kinds: HashMap<String, u64> = HashMap::new();
    for seed in seeds(n) {
        let t = commander_table(seed);
        let (outcome, ran_out) = fuzz_commander(&t, seed, &mut kinds, |_, _| {});
        match outcome {
            Outcome::Stalled(StallReason::Turns) => stalls.push((seed, StallReason::Turns)),
            Outcome::Stalled(
                reason @ (StallReason::DecisionsPerTurn
                | StallReason::StateBasedIterations
                | StallReason::Capacity),
            ) => {
                panic!(
                    "seed {seed}: stalled on {reason:?} ({ran_out:?})\n\
                     repeat: VELLUM_FUZZ_FIRST_SEED={seed} VELLUM_FUZZ_GAMES=1 cargo test -p vellum_search --test all commander::commander_games_keep_the_invariants -- --exact --ignored"
                );
            }
            Outcome::Win(_) | Outcome::Draw => {}
        }
    }
    if std::env::var_os("VELLUM_FUZZ_GAMES").is_some() {
        println!(
            "{n} four-seat Commander games, {} stalled: {stalls:?}",
            stalls.len()
        );
    }
}

/// A fast non-ignored check that a seeded four-seat Commander game passes `SameState`,
/// non-empty decisions, `check_references`, and debug invariants throughout.
#[test]
fn a_four_seat_commander_game_checks_references_and_invariants() {
    let t = commander_table(0);
    let mut kinds = HashMap::new();
    let (outcome, ran_out) = fuzz_commander(&t, 0, &mut kinds, |_, _| {});
    assert!(
        !matches!(
            outcome,
            Outcome::Stalled(
                StallReason::DecisionsPerTurn
                    | StallReason::StateBasedIterations
                    | StallReason::Capacity
            )
        ),
        "stalled on {outcome:?} ({ran_out:?})"
    );
    assert!(kinds.values().sum::<u64>() > 0);
}

/// Reaches four-seat combat with `Propaganda` on the battlefield under a defending player so
/// `vellum_engine::check_references` exercises multiplayer attack-cost pricing directly.
#[test]
fn four_seat_commander_combat_with_propaganda_checks_references() {
    let attackers: &Decklist = &[(20, names::ISLAND), (20, names::MEMNITE)];
    let propagator: &Decklist = &[(20, names::ISLAND), (20, names::PROPAGANDA)];
    let bystanders: &Decklist = &[(40, names::PLAINS)];
    let lists: [&Decklist; SEATS] = [attackers, propagator, bystanders, bystanders];
    let leaders: Vec<_> = COMMANDERS.iter().map(|&c| [(1u8, c)]).collect();
    let leader_slices: Vec<&Decklist> = leaders.iter().map(<[(u8, &str); 1]>::as_slice).collect();
    let t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leader_slices, &[])
        .expect("propaganda commander table");

    let mut saw_propaganda_attack = false;
    for seed in 0..8 {
        let mut kinds = HashMap::new();
        let _ = fuzz_commander(&t, seed, &mut kinds, |s, d| {
            if !matches!(d.kind, DecisionKind::Attacker | DecisionKind::AttackTarget) {
                return;
            }
            let active = s.turn().active();
            let obs = Observation::new(s, active);
            let propaganda_defends = obs.battlefield().iter().any(|&slot| {
                obs.controller(slot) != active
                    && obs
                        .card(slot)
                        .is_some_and(|card| t.def(card).name == names::PROPAGANDA)
            });
            if propaganda_defends {
                saw_propaganda_attack = true;
            }
        });
        if saw_propaganda_attack {
            break;
        }
    }
    assert!(
        saw_propaganda_attack,
        "expected a four-seat DeclareAttackers decision while Propaganda defends"
    );
}

/// Has `leaver` concede at the open decision of a copy of `s`, and answers the next 40
/// decisions of the others at random. A panic in the engine fails the test, as does a decision
/// with no candidates or one asked of the player who left.
///
/// A player who concedes during a subgame leaves only the subgame (CR 730.1a: it is "a
/// completely separate Magic game"). They play on in the main game once it resumes, and in any
/// subgame that starts later, so the check is only for games they are not a player of. Returns
/// whether they were asked something in such a later subgame.
fn plays_on_without(t: &GameTable, s: &State<Large>, leaver: Seat, seed: u64) -> bool {
    let mut s = s.clone();
    let mut x = Scratch::<Large>::new();
    let mut rng = vellum_engine::rng::SplitMix64::new(seed);
    let depth = s.subgame_depth();
    let mut resumed = false;
    let mut in_later_subgame = false;
    concede(&mut s, t, &mut x, leaver);
    assert!(
        s.outcome().is_some() || !s.players().contains(leaver),
        "{leaver:?} conceded a game that goes on with them"
    );
    for _ in 0..40 {
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            break;
        };
        assert!(!d.is_empty(), "a decision with no candidates: {d:?}");
        resumed |= s.subgame_depth() < depth;
        if !s.players().contains(leaver) {
            assert_ne!(d.decider, leaver, "a decision for the player who left");
        } else if d.decider == leaver {
            in_later_subgame |= resumed && s.subgame_depth() >= depth;
        }
        if let Err(v) = vellum_engine::check_references(&s, t) {
            panic!("a reference: {v:?}");
        }
        let c = Choice::at(rng.below(d.len() as u64));
        apply(&mut s, t, &mut x, &mut Replay, c);
    }
    assert!(
        !matches!(
            s.outcome(),
            Some(Outcome::Stalled(
                StallReason::Capacity | StallReason::StateBasedIterations
            ))
        ),
        "stalled: {:?}",
        x.capacity_stall()
    );
    in_later_subgame
}

/// Names the position when the engine panics after a concession.
struct Leaving(String);

impl Drop for Leaving {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("the panic came after {}", self.0);
        }
    }
}

/// In seeded four-seat Commander games, the player asked, and then the next player in turn
/// order, concedes at each kind of open question, and the game goes on without them
/// (CR 800.4). Each kind is tried the first `tries` times it
/// comes up in a game.
fn players_leave_at_each_question(seeds: impl IntoIterator<Item = u64>, tries: u32) {
    let mut reached: BTreeMap<String, u32> = BTreeMap::new();
    for seed in seeds {
        let t = commander_table(seed);
        let mut seen: HashMap<String, u32> = HashMap::new();
        let mut kinds = HashMap::new();
        fuzz_commander(&t, seed, &mut kinds, |s, d| {
            let pending = format!("{:?}", s.pending());
            let question = pending
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or_default();
            let kind = format!("{question} {:?} {:?}", d.kind, d.prompt.purpose);
            let count = seen.entry(kind.clone()).or_default();
            *count += 1;
            // Twenty tries at every kind of question take minutes in some games, so once the
            // search's time is used the game it is in is played out without them.
            if *count > tries || out_of_time() {
                return;
            }
            *reached.entry(kind.clone()).or_default() += 1;
            for leaver in [d.decider, s.next_player(d.decider)] {
                let _at = Leaving(format!(
                    "{leaver:?} conceded at {kind} ({:?}'s), occurrence {count} in seed {seed}",
                    d.decider
                ));
                plays_on_without(&t, s, leaver, seed ^ u64::from(*count));
            }
        });
    }
    if std::env::var_os("VELLUM_FUZZ_GAMES").is_some() {
        println!("{reached:#?}");
    }
    for question in [
        "Casting",
        "Resolving",
        "DeclareAttackers",
        "DeclareBlockers",
    ] {
        assert!(
            reached.keys().any(|kind| kind.starts_with(question)),
            "no {question} question came up: {reached:?}"
        );
    }
}

#[test]
fn a_player_leaves_at_each_open_question() {
    players_leave_at_each_question(0..1, 2);
}

/// A departing opponent takes Helm of Awakening with them. The caster can still cast their
/// Securitron Squadron, but can pay its squad cost one fewer time.
#[test]
fn a_squad_choice_loses_unaffordable_counts_when_an_opponent_leaves() {
    let deck: &Decklist = &[
        (97, names::PLAINS),
        (1, names::HELM_OF_AWAKENING),
        (1, names::SECURITRON_SQUADRON),
    ];
    let leader: &Decklist = &[(1, names::ADELINE_RESPLENDENT_CATHAR)];
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &CARDS,
        &[deck; SEATS],
        &[leader; SEATS],
        &[],
    )
    .expect("commander table");
    let mut s = State::<Large>::deal(&t, 0, Profile::EXACT).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    let card = |player, name| {
        s.library(player)
            .iter()
            .copied()
            .find(|&slot| s.definition_name(&t, slot) == name)
            .expect("card in library")
    };
    let squadron = card(Seat::P0, names::SECURITRON_SQUADRON);
    let helm = card(Seat::P1, names::HELM_OF_AWAKENING);
    s.board().place(squadron, Zone::Hand).unwrap();
    s.board().place(helm, Zone::Battlefield).unwrap();
    rederive(&mut s, &t).unwrap();

    for (mana, before, after) in [(7, 2, 1), (4, 1, 0)] {
        let mut s = s.clone();
        s.add_mana(Seat::P0, None, ManaColor::White, mana).unwrap();
        let mut x = Scratch::new();
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("expected priority");
        };
        let cast = (0..d.len())
            .map(Choice::at)
            .find(|&choice| {
                matches!(d.candidates.option(choice), Some(Opt::Cast { slot, .. }) if slot == squadron)
            })
            .expect("the squadron is castable");
        apply(&mut s, &t, &mut x, &mut Replay, cast);
        let choices = |s: &State<Large>| {
            let d = compute_decision(s, &t, &mut Sink::off()).unwrap();
            assert_eq!(d.prompt.purpose, Purpose::Squad);
            d.candidates.options().collect::<Vec<_>>()
        };
        assert_eq!(
            choices(&s),
            (0..=before).map(Opt::Number).collect::<Vec<_>>()
        );

        concede(&mut s, &t, &mut x, Seat::P1);
        assert_eq!(
            choices(&s),
            (0..=after).map(Opt::Number).collect::<Vec<_>>()
        );
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(after));
        assert_eq!(s.player(Seat::P0).mana()[ManaColor::White], 2);
    }
}

/// A player who concedes one subgame is asked for their mulligan and more in the next, which has
/// the same depth. The random games' check once took that for a question in the game they left.
#[test]
fn a_player_who_leaves_a_subgame_plays_in_the_next_one() {
    let deck: &Decklist = &[(20, names::PLAINS), (20, names::SHAHRAZAD)];
    let lists = [deck; SEATS];
    let leaders: Vec<_> = COMMANDERS.iter().map(|&c| [(1u8, c)]).collect();
    let leaders: Vec<&Decklist> = leaders.iter().map(<[(u8, &str); 1]>::as_slice).collect();
    let t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leaders, &[])
        .expect("a table of Shahrazads");
    let mut s = State::<Large>::deal(&t, 0, Profile::EXACT).expect("deal");
    let mut x = Scratch::<Large>::new();
    let mut rng = vellum_engine::rng::SplitMix64::new(0);
    // Play until a subgame has started, then leave two players in it.
    let decision = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before a subgame");
        };
        if s.in_subgame() {
            break d;
        }
        let c = Choice::at(rng.below(d.len() as u64));
        apply(&mut s, &t, &mut x, &mut Replay, c);
    };
    let leaver = decision.decider;
    while s.players().count() > 2 {
        let other = s.next_player(leaver);
        concede(&mut s, &t, &mut x, other);
    }
    assert!(
        (0..100).any(|seed| plays_on_without(&t, &s, leaver, seed)),
        "no game reached a second subgame"
    );
}

/// [`a_player_leaves_at_each_open_question`] in more games, and more often in each.
#[test]
#[ignore = "random four-seat Commander games: `just fuzz` plays them"]
fn players_leave_long_commander_games() {
    players_leave_at_each_question(seeds(games(8)), 20);
}

/// Plays the mulligans of a four-seat game, keeping every hand, with `leaves` naming who
/// concedes at the question asked after `kept` answers. No later decision is theirs, nobody
/// is asked to declare twice, and the first turn is a player's who is still in the game.
fn leaves_during_the_mulligans(kept: usize, leaves: impl Fn(Seat) -> Seat) {
    let t = commander_table(0);
    assert_eq!(t.format().starting_life(), 40);
    assert_eq!(t.format().losses().commander_damage, Some(21));
    let mut s = State::<Large>::deal(&t, 0, Profile::EXACT).expect("deal");
    let mut x = Scratch::<Large>::new();
    let mut left = None;
    let mut declared = Vec::new();
    for asked in 0.. {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if asked == kept && left.is_none() {
            let departing = leaves(d.player);
            concede(&mut s, &t, &mut x, departing);
            left = Some(departing);
            continue;
        }
        assert_ne!(
            Some(d.player),
            left,
            "a decision for the player who left: {d:?}"
        );
        if d.kind == DecisionKind::Priority {
            assert_ne!(
                Some(s.turn().active()),
                left,
                "the turn of a player who left"
            );
            break;
        }
        if d.kind == DecisionKind::KeepOrMulligan {
            assert!(
                !declared.contains(&d.player),
                "asked to declare twice: {d:?}"
            );
            declared.push(d.player);
        }
        // Keep, or the first answer to anything else.
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(0));
    }
}

#[test]
fn a_starting_player_who_leaves_during_the_mulligans_takes_no_turn() {
    leaves_during_the_mulligans(0, |starting| starting);
}

#[test]
fn a_starting_player_who_leaves_after_play_or_draw_takes_no_turn_during_the_mulligans() {
    // The second question is the starting player's own mulligan declaration.
    leaves_during_the_mulligans(1, |starting| starting);
}

#[test]
fn the_last_player_to_declare_a_mulligan_can_leave() {
    // After the play-or-draw choice and three declarations.
    leaves_during_the_mulligans(4, |asked| asked);
}

#[test]
fn zz_repro_outlet() {
    use vellum_engine::rng::SplitMix64;
    use vellum_search::{ROLLOUT_TEMPERATURE, RolloutPolicy, Softmax};
    let decks: Vec<_> = ["commander-urza", "commander-reki", "commander-griselbrand", "commander-adeline"]
        .iter()
        .map(|k| {
            let d = named(k).unwrap();
            (d.list, [(1u8, d.commanders[0])])
        })
        .collect();
    let lists: Vec<&Decklist> = decks.iter().map(|(l, _)| *l).collect();
    let leaders: Vec<&Decklist> = decks.iter().map(|(_, l)| l.as_slice()).collect();
    use vellum_engine::card::Colors;
    let ids = [Colors::EACH[1], Colors::EACH[4], Colors::EACH[2], Colors::EACH[0]];
    let t = GameTable::with_commanders(vellum_engine::Format::commander(), &CARDS, &lists, &leaders, &ids).unwrap();
    let policy = RolloutPolicy::new(&t);
    for bit in 2..4u64 {
        let seed = 0x00C0_FEEE ^ bit;
        let mut s = State::<Large>::deal(&t, seed, Profile::SMART).unwrap();
        let mut rng = SplitMix64::new(seed);
        let mut x = Scratch::new();
        let mut n = 0;
        loop {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else { break };
            if s.turn().number() > 30 || s.outcome().is_some() { break; }
            if let Err(v) = vellum_engine::check_references(&s, &t) {
                panic!("seed bit {bit} turn {} decision {n}: {v:?} {d:?}", s.turn().number());
            }
            n += 1;
            let mut soft = Softmax { rng: &mut rng, temperature: ROLLOUT_TEMPERATURE };
            let c = policy.choose_soft(&t, Observation::new(&s, d.decider), &d, &mut soft);
            apply(&mut s, &t, &mut x, &mut Replay, c);
        }
        eprintln!("bit {bit}: ok, turn {} {n} {:?}", s.turn().number(), s.outcome());
    }
}
