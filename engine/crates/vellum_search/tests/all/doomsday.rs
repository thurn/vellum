//! The Doomsday deck (`decks::LEGACY_DOOMSDAY`): the pile, the zero-mana ways to crack it and the
//! stack fights around it, each played from the real cards, then seeded games of the whole deck,
//! and how the rollout policy's `goals` rule plays it.

use vellum_card_names::decks::{LEGACY_DOOMSDAY, LEGACY_DOOMSDAY_SIDEBOARD, named};
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::{
    Decision, Format, GameTable, Opt, Profile, Replay, Scratch, Small, State, Step, apply, next,
    observe,
};
use vellum_scenario::Live;
use vellum_scenario::prelude::*;
use vellum_search::{
    Agent, AgentDecision, DEEP_SEARCHER, Family, Knowledge, LongSearch, Options, RolloutPolicy,
    Rules, Settings,
};

mod cards;
mod mana;
mod plans;

/// A decklist as owned entries.
type Cards = Vec<(u8, &'static str)>;

fn size(deck: &[(u8, &str)]) -> usize {
    deck.iter().map(|&(n, _)| usize::from(n)).sum()
}

/// `main` and `side` after taking `out` from the main deck and putting `into` there, the two
/// lists the next game of a match starts with.
fn board(out: &[(u8, &'static str)], into: &[(u8, &'static str)]) -> (Cards, Cards) {
    let mut main = LEGACY_DOOMSDAY.to_vec();
    let mut side = LEGACY_DOOMSDAY_SIDEBOARD.to_vec();
    for &(count, card) in out {
        let slot = main.iter_mut().find(|entry| entry.1 == card).unwrap();
        slot.0 -= count;
        match side.iter_mut().find(|entry| entry.1 == card) {
            Some(entry) => entry.0 += count,
            None => side.push((count, card)),
        }
    }
    for &(count, card) in into {
        let slot = side.iter_mut().find(|entry| entry.1 == card).unwrap();
        slot.0 -= count;
        match main.iter_mut().find(|entry| entry.1 == card) {
            Some(entry) => entry.0 += count,
            None => main.push((count, card)),
        }
    }
    main.retain(|entry| entry.0 > 0);
    side.retain(|entry| entry.0 > 0);
    (main, side)
}

#[test]
fn the_doomsday_decklist_is_registered_with_its_sideboard() {
    let deck = named("legacy-doomsday").unwrap();
    assert_eq!(size(deck.list), 60);
    assert_eq!(size(deck.sideboard), 15);
    assert!(!deck.shared);
}

#[test]
fn doomsday_seeded_mainboard_and_sideboarded_games_finish() {
    let doomsday = named("legacy-doomsday").unwrap();
    let control = named("legacy-jeskai-control").unwrap();
    let configurations = [
        board(
            &[(3, DAZE), (3, THOUGHTSEIZE)],
            &[(3, FORCE_OF_NEGATION), (3, FATAL_PUSH)],
        ),
        board(
            &[(2, EDGE_OF_AUTUMN), (2, PERSONAL_TUTOR)],
            &[
                (2, FLUSTERSTORM),
                (1, VOICE_OF_VICTORY),
                (1, JACE_WIELDER_OF_MYSTERIES),
            ],
        ),
        board(
            &[(2, LOTUS_PETAL), (3, PONDER)],
            &[(2, MURKTIDE_REGENT), (3, LEYLINE_OF_THE_VOID)],
        ),
    ];
    let mut seed = 200;
    for opponent in [doomsday.list, control.list] {
        let other_side = if opponent == doomsday.list {
            doomsday.sideboard
        } else {
            control.sideboard
        };
        seed += 1;
        crate::families::play_legacy_lands_fixture(
            seed,
            [doomsday.list, opponent],
            [doomsday.sideboard, other_side],
        );
        for (main, side) in &configurations {
            assert_eq!(size(main), 60);
            assert_eq!(size(side), 15);
            seed += 1;
            crate::families::play_legacy_lands_fixture(seed, [main, opponent], [side, other_side]);
        }
    }
}

fn mirror_table() -> GameTable {
    let deck = named("legacy-doomsday").unwrap();
    GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [deck.list, deck.list],
        [deck.sideboard, deck.sideboard],
    )
    .unwrap()
}

/// Whether the Doomsday mirror of game `seed`, dealt as `just play greedy greedy --deck
/// legacy-doomsday` deals it and played by the rollout policy with `rules` on both seats,
/// casts Doomsday before it ends or reaches 3,000 decisions.
fn mirror_casts_doomsday(seed: u64, rules: Rules) -> bool {
    let t = mirror_table();
    let policy = RolloutPolicy::with_rules(&t, Knowledge::Tuned, rules);
    let mut s = State::<Small>::deal(&t, seed, Profile::SMART).unwrap();
    let mut x = Scratch::new();
    for _ in 0..3_000 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            return false;
        };
        let c = policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d);
        if let Some(Opt::Cast { slot, .. }) = d.candidates.option(c)
            && s.definition_name(&t, slot) == DOOMSDAY
        {
            return true;
        }
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
    false
}

#[test]
fn doomsday_mirror_under_goals_never_casts_doomsday() {
    for seed in 1..=10 {
        assert!(
            !mirror_casts_doomsday(seed, goals()),
            "seed {seed}: the rollout policy with goals cast Doomsday"
        );
    }
    assert!(
        (1..=10).any(|seed| mirror_casts_doomsday(seed, Rules::default())),
        "without goals no seed casts Doomsday, so the test shows nothing"
    );
}

/// `deck` without `out`, one copy a name.
fn rest_of(deck: &[(u8, &'static str)], out: &[&str]) -> Vec<&'static str> {
    let mut cards: Vec<&'static str> = deck
        .iter()
        .flat_map(|&(n, card)| std::iter::repeat_n(card, usize::from(n)))
        .collect();
    for card in out {
        let i = cards.iter().position(|c| c == card).expect("in the deck");
        cards.remove(i);
    }
    cards
}

/// The land position from a Doomsday mirror: on turn 6 seat 0 has played no land and holds
/// two lands among counterspells and a tutor, while seat 1 controls Cavern of Souls and holds
/// Dark Ritual, Thassa's Oracle and lands. Each library is the rest of the deck.
fn land_position() -> Scenario {
    const MINE: [&str; 8] = [
        DAZE,
        PERSONAL_TUTOR,
        UNDERGROUND_SEA,
        FORCE_OF_WILL,
        POLLUTED_DELTA,
        PONDER,
        FORCE_OF_WILL,
        THOUGHTSEIZE,
    ];
    const THEIRS: [&str; 6] = [
        DARK_RITUAL,
        THASSAS_ORACLE,
        UNDERCITY_SEWERS,
        UNDERGROUND_SEA,
        UNDERGROUND_SEA,
        THOUGHTSEIZE,
    ];
    let mut theirs = THEIRS.to_vec();
    theirs.push(CAVERN_OF_SOULS);
    Scenario::new("Turn 6 with no land on the battlefield and two in hand")
        .at(6, P0, TurnStep::PrecombatMain)
        .hand(P0, &MINE)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &MINE).leak())
        .battlefield(P1, &[CAVERN_OF_SOULS])
        .hand(P1, &THEIRS)
        .library(P1, rest_of(LEGACY_DOOMSDAY, &theirs).leak())
}

/// The champion's answer at the land position's first decision, with `goals` or not, at 1M
/// steps from `seed`: whether it plays a land, and a line of its means by candidate.
fn land_answer(goals: bool, seed: u64) -> (bool, String) {
    let (t, mut s) = vellum_scenario::position(&CARDS, &land_position()).unwrap();
    let mut x = Scratch::new();
    let Step::Decide(d): Step<Small> = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(
        (d.decider, d.kind),
        (P0, vellum_engine::DecisionKind::Priority)
    );
    let family = Family {
        options: Options {
            goals,
            ..DEEP_SEARCHER.options
        },
        ..DEEP_SEARCHER
    };
    let settings = Settings {
        family,
        work: 1_000_000,
        threads: 1,
        miniature: None,
    };
    let mut agent = LongSearch::new(&t, settings, seed);
    let c = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    let land = matches!(d.candidates.option(c), Some(Opt::PlayLand(_)));
    (land, means(&t, &s, &d, agent.last_search()))
}

/// The search's mean for passing and for each land play, as `pass 0.41, Polluted Delta 0.44`.
fn means(t: &GameTable, s: &State, d: &Decision, search: Option<&vellum_search::Search>) -> String {
    let Some(search) = search else {
        return "no search".to_owned();
    };
    (0..d.len())
        .filter_map(|i| {
            let label = match d.candidates.option(vellum_engine::Choice(i as u16))? {
                Opt::Pass => "pass".to_owned(),
                Opt::PlayLand(slot) => s.definition_name(t, slot).to_owned(),
                _ => return None,
            };
            let mean = search.means.get(i).copied().flatten();
            Some(format!(
                "{label} {}",
                mean.map_or("-".to_owned(), |m| format!("{m:.3}"))
            ))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn the_champion_with_goals_plays_a_land_on_turn_six() {
    for seed in 0..=2 {
        let (_, without) = land_answer(false, seed);
        let (land, with) = land_answer(true, seed);
        println!("seed {seed}: with goals {with}; without {without}");
        assert!(land, "seed {seed}: with goals it passed the turn: {with}");
    }
}

fn goals() -> Rules {
    Rules {
        goals: true,
        ..Rules::default()
    }
}

/// Doomsday's search of the library and graveyard: with `goals` the rollout policy takes
/// Thassa's Oracle, the card most relevant to its win, before the library's first card.
#[test]
fn goals_picks_the_card_most_relevant_to_a_win_for_a_pile() {
    const PICK: Scenario = Scenario::new("Doomsday over a library with Thassa's Oracle in it")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[DOOMSDAY])
        .graveyard(P0, &[BRAINSTORM])
        .library(
            P0,
            &[
                ISLAND,
                FORCE_OF_WILL,
                THASSAS_ORACLE,
                PONDER,
                PLAINS,
                MOUNTAIN,
            ],
        );
    let mut live = Live::new(&CARDS, &PICK).unwrap();
    live.act(Action::cast(P0, DOOMSDAY)).unwrap();
    live.act(Resolve).unwrap();
    let Step::Decide(d) = live.position(ME.picks(ISLAND)).unwrap() else {
        panic!("Doomsday asks for a card");
    };
    let t = live.table();
    let obs = observe_of(&live);
    let pick = |rules| {
        live.name_of(
            &d,
            RolloutPolicy::with_rules(t, Knowledge::Tuned, rules).choose(t, obs, &d),
        )
    };
    assert_eq!(pick(goals()), Some(THASSAS_ORACLE));
    assert_ne!(pick(Rules::default()), Some(THASSAS_ORACLE));
}

fn observe_of(live: &Live) -> vellum_engine::Observation<'_, Small> {
    vellum_engine::Observation::new(live.state(), P0)
}

/// With `goals`, the rollout policy counters a spell that wins or empties its caster's
/// library, however little the card is worth on its own; without, it lets it resolve.
#[test]
fn goals_counters_the_pieces_of_a_shortcut() {
    for piece in [THASSAS_ORACLE, DOOMSDAY] {
        let scenario = Scenario::new("The opponent casts a shortcut piece into Counterspell")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P0, &[COUNTERSPELL])
            .battlefield(P1, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
            .hand(P1, &[THASSAS_ORACLE, DOOMSDAY]);
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        live.act(Action::cast(P1, piece)).unwrap();
        let Step::Decide(d) = live.position(Action::pass(P0)).unwrap() else {
            panic!("seat 0 gets priority");
        };
        assert_eq!(
            (d.decider, d.kind),
            (P0, vellum_engine::DecisionKind::Priority)
        );
        let t = live.table();
        let obs = observe_of(&live);
        let counters = |rules| {
            let c = RolloutPolicy::with_rules(t, Knowledge::Tuned, rules).choose(t, obs, &d);
            matches!(d.candidates.option(c), Some(Opt::Cast { .. }))
        };
        assert!(
            !counters(Rules::default()),
            "{piece}: countered without goals"
        );
        assert!(
            counters(goals()),
            "{piece}: with goals it let the spell resolve"
        );
    }
}

/// Doomsday cast with no more than five cards in its caster's library and graveyard finds all
/// of them unasked and asks only for their order. Its search still looks at the library, so
/// the caster knows every card it orders, and each game a search samples from the caster's
/// view deals those cards as they are and asks the same question. A search once applied the
/// real question's answer to a sampled game that had dealt two of them the same card, which
/// offered one answer fewer, and the engine panicked on an answer out of range.
#[test]
fn doomsday_that_finds_every_card_unasked_orders_cards_its_caster_knows() {
    use vellum_engine::rng::SplitMix64;
    use vellum_engine::{Choice, DecisionKind, Observation, Seat};

    let scenario =
        Scenario::new("Doomsday with four cards in the library and one in the graveyard")
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[DOOMSDAY])
            .library(P0, &[ISLAND, PLAINS, FOREST, MOUNTAIN])
            .graveyard(P0, &[COUNTERSPELL])
            .library(P1, &[ISLAND, ISLAND]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    s.set_profile(Profile::SMART);
    let mut x = Scratch::new();
    // P0 casts Doomsday, and every other decision takes its first answer, until P0 is asked
    // for an object.
    let mut question = None;
    for _ in 0..50 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::ChooseObject && d.player == Seat::P0 {
            question = Some(d);
            break;
        }
        let cast = (0..d.len())
            .map(|i| Choice(i.try_into().unwrap()))
            .find(|&c| {
                matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. })
                    if s.definition_name(&t, slot) == DOOMSDAY)
            });
        apply(&mut s, &t, &mut x, &mut Replay, cast.unwrap_or(Choice(0)));
    }
    let question = question.expect("Doomsday asks for the order of its pile");
    assert!(
        s.pending().paused().is_some(),
        "Doomsday is still resolving"
    );
    let pile: Vec<_> = question.object_candidates().collect();
    assert_eq!(pile.len(), 5, "five different cards to order: {question:?}");
    for &slot in &pile {
        assert!(s.knows(Seat::P0, slot), "P0 searched past {slot:?}");
    }
    let mut rng = SplitMix64::new(7);
    for _ in 0..20 {
        let mut sampled = Observation::new(&s, Seat::P0).determinize(&t, &mut rng);
        for &slot in &pile {
            assert_eq!(
                sampled.definition_name(&t, slot),
                s.definition_name(&t, slot)
            );
        }
        let Step::Decide(d) = next(&mut sampled, &t, &mut x, &mut Replay) else {
            panic!("the sampled game ended");
        };
        assert_eq!(d, question);
    }
}

/// Turn 14 of a goldfish game of the champion with `prove` and `goals`, when it passed with
/// Underground Sea and Swamp in hand: five lands out, a hand of Dark Ritual, Daze, two
/// Force of Will and Edge of Autumn, and the opponent a goldfish.
fn idle_position() -> Scenario {
    const MINE: [&str; 7] = [
        DARK_RITUAL,
        DAZE,
        UNDERGROUND_SEA,
        SWAMP,
        EDGE_OF_AUTUMN,
        FORCE_OF_WILL,
        FORCE_OF_WILL,
    ];
    const OUT: [&str; 5] = [
        UNDERCITY_SEWERS,
        UNDERGROUND_SEA,
        UNDERGROUND_SEA,
        ISLAND,
        UNDERGROUND_SEA,
    ];
    let mut owned = MINE.to_vec();
    owned.extend(OUT);
    Scenario::new("Turn 14 with two lands in hand and nothing to cast")
        .at(14, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &OUT)
        .hand(P0, &MINE)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .hand(P1, &MINE)
        .library(P1, rest_of(LEGACY_DOOMSDAY, &MINE).leak())
}

/// The champion's search can find passing a hair better than playing a land when every line
/// wins in the end, as on this goldfish turn. The guard holds the land play against passing,
/// so passing has to win by the anchor's margin, but it does not hold a pass against a pass.
#[test]
fn the_guard_holds_a_land_play_against_passing() {
    let (t, mut s) = vellum_scenario::position(&CARDS, &idle_position()).unwrap();
    let mut x = Scratch::new();
    let Step::Decide(d): Step<Small> = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game is over before it starts");
    };
    let pass = vellum_engine::Choice(0);
    let lands: Vec<_> = (0..d.len() as u16)
        .map(vellum_engine::Choice)
        .filter(|&c| matches!(d.candidates.option(c), Some(Opt::PlayLand(_))))
        .collect();
    assert_eq!(d.candidates.option(pass), Some(Opt::Pass));
    assert_eq!(lands.len(), 2, "Underground Sea and Swamp");
    let options = Options {
        prove: true,
        goals: true,
        ..DEEP_SEARCHER.options
    };
    let policy = RolloutPolicy::with_rules(
        &t,
        Knowledge::Tuned,
        Rules {
            hold: true,
            waste: true,
            walker: true,
            goals: true,
        },
    );
    let obs = observe(&s, &t, &mut x, P0);
    for land in lands {
        assert!(
            vellum_search::guarded(&t, &policy, obs, &d, land, pass, options),
            "passing replaced the land play by a margin of noise"
        );
        assert!(
            !vellum_search::guarded(&t, &policy, obs, &d, pass, land, options),
            "a land play is held against nothing when the default is to pass"
        );
    }
}

fn goldfish_settings() -> Settings {
    Settings {
        family: Family {
            options: Options {
                prove: true,
                goals: true,
                ..DEEP_SEARCHER.options
            },
            ..DEEP_SEARCHER
        },
        // Enough for the prover's sixteenth and the plan check's replays in sixteen worlds.
        work: 200_000,
        threads: 1,
        miniature: None,
    }
}

/// In seed 6 the agent held two Forces while trying to win with Ritual and Doomsday.
/// A cycler in the opposing hand gives it another chance to respond, even though
/// cycling does nothing to the pile. Give every sampled hand that response.
#[test]
fn goldfish_can_build_the_pile_past_an_opponents_cycling() {
    const HAND: [&str; 5] = [DARK_RITUAL, DOOMSDAY, FORCE_OF_WILL, FORCE_OF_WILL, ISLAND];
    const OUT: [&str; 2] = [UNDERCITY_SEWERS, UNDERGROUND_SEA];
    let mut owned = HAND.to_vec();
    owned.extend(OUT);
    let scenario = Scenario::new("Ritual into Doomsday against a cycler")
        .battlefield(P0, &OUT)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .hand(P1, &[STREET_WRAITH])
        .library(P1, &[STREET_WRAITH; 4]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut x = Scratch::new();
    let mut settings = goldfish_settings();
    // Replay cycling at every priority over two turns, as in the benchmark.
    settings.work = 3_000_000;
    settings.miniature = Some(vellum_search::Miniature {
        pimc_worlds: 1,
        scoring_worlds: 1,
    });
    let mut agent = LongSearch::<Small>::new(&t, settings, 6);
    let mut at = AgentDecision(0);
    let first = s.turn().number();
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P0));
                assert_eq!(agent.prover_stats().completed, 1);
                return;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= first + 2);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P0 {
            let c = agent.choose(obs, &d, at);
            if at == AgentDecision(0) {
                assert_eq!(agent.prover_stats().proofs, 1);
                assert!(agent.follows_plan(), "{:?}", agent.prover_stats());
            }
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

/// Seed 18 passed with a freshly drawn Island as its only play, twice.
#[test]
fn goldfish_plays_the_island_after_a_quiet_first_main() {
    const POSITION: Scenario = Scenario::new("Island after Brainstorm")
        .at(14, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP).tapped(),
                Permanent::new(UNDERGROUND_SEA).tapped(),
            ],
        )
        .hand(
            P0,
            &[
                PERSONAL_TUTOR,
                CONSIDER,
                FORCE_OF_WILL,
                ISLAND,
                THASSAS_ORACLE,
            ],
        )
        .library(P0, &[DOOMSDAY; 20])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &POSITION).unwrap();
    let mut x = Scratch::new();
    let mut agent = LongSearch::<Small>::new(&t, goldfish_settings(), 18);
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before the second main phase");
        };
        assert_eq!(s.turn().active(), P0);
        let obs = observe(&s, &t, &mut x, d.decider);
        if d.decider == P0 && s.turn().step() == TurnStep::PostcombatMain {
            let c = agent.choose(obs, &d, AgentDecision(0));
            assert!(matches!(d.candidates.option(c), Some(Opt::PlayLand(_))));
            return;
        }
        let pass = vellum_search::PassAgent.choose(obs, &d, AgentDecision(0));
        apply(&mut s, &t, &mut x, &mut Replay, pass);
    }
}

/// Seeds 0 and 23 spent the payoff as a creature while the library was still full.
#[test]
fn goldfish_saves_the_oracle_for_a_short_library() {
    for (library, cast) in [(&[ISLAND; 48][..], false), (&[ISLAND; 2][..], true)] {
        let scenario = Scenario::new("An Oracle and two blue sources")
            .battlefield(P0, &[UNDERGROUND_SEA, UNDERGROUND_SEA])
            .hand(P0, &[THASSAS_ORACLE])
            .library(P0, library);
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        let Step::Decide(d) = live.position(ME.casts(THASSAS_ORACLE)).unwrap() else {
            panic!("the player has priority");
        };
        let t = live.table();
        let policy = RolloutPolicy::with_rules(t, Knowledge::Tuned, goals());
        let c = policy.choose(t, observe_of(&live), &d);
        assert_eq!(
            matches!(d.candidates.option(c), Some(Opt::Cast { .. })),
            cast
        );
    }
}

/// Seed 23 spent both Oracles against an opponent who passed. Keep the library
/// from turn six, but narrow the hand to the tutor and the first Oracle so the
/// search can compare both casts within the test's budget.
#[test]
fn goldfish_search_saves_the_oracle_while_holding_a_tutor() {
    let mut library = rest_of(
        LEGACY_DOOMSDAY,
        &[
            UNDERCITY_SEWERS,
            UNDERGROUND_SEA,
            BRAINSTORM,
            PERSONAL_TUTOR,
            DAZE,
            UNDERGROUND_SEA,
            THOUGHTSEIZE,
            POLLUTED_DELTA,
            THASSAS_ORACLE,
            THASSAS_ORACLE,
        ],
    );
    let second = Scenario::new("The second Oracle after drawing it")
        .at(8, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERCITY_SEWERS, UNDERGROUND_SEA, THASSAS_ORACLE])
        .hand(P0, &[THASSAS_ORACLE, PERSONAL_TUTOR])
        .library(P0, library.clone().leak())
        .library(P1, &[ISLAND; 48]);
    library.insert(0, THASSAS_ORACLE);
    let first = second
        .at(6, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERCITY_SEWERS, UNDERGROUND_SEA])
        .library(P0, library.leak());
    assert!(!search_casts_oracle(&first));
    assert!(!search_casts_oracle(&second));
}

#[test]
fn goldfish_search_casts_the_oracle_for_a_win() {
    const POSITION: Scenario = Scenario::new("Devotion equals library size")
        .battlefield(P0, &[UNDERCITY_SEWERS, UNDERGROUND_SEA])
        .hand(P0, &[THASSAS_ORACLE])
        .library(P0, &[ISLAND; 2])
        .library(P1, &[ISLAND; 48]);
    assert!(search_casts_oracle(&POSITION));
}

fn search_casts_oracle(scenario: &Scenario) -> bool {
    let mut live = Live::new(&CARDS, scenario).unwrap();
    let Step::Decide(d) = live.position(ME.casts(THASSAS_ORACLE)).unwrap() else {
        panic!("the player has priority");
    };
    let t = live.table();
    let mut agent = LongSearch::new(t, goldfish_settings(), 23);
    let c = agent.choose(observe_of(&live), &d, AgentDecision(0));
    matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. })
        if live.state().definition_name(t, slot) == THASSAS_ORACLE)
}

/// Replay seed 0 up to the bottom picks. The champion put Dark Ritual and
/// Doomsday back, then played Thassa's Oracle on turn two and won by damage.
#[test]
fn goldfish_keeps_the_pile_spell_after_three_mulligans() {
    let t = mirror_table();
    let mut s = State::<Small>::deal(&t, 0, Profile::SMART).unwrap();
    let mut x = Scratch::new();
    let mut agent = LongSearch::new(&t, goldfish_settings(), 0);
    let mut picks = 0;
    let mut mulligans = 0;
    while picks < 3 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("expected a mulligan decision");
        };
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider != P0 {
            vellum_search::PassAgent.choose(obs, &d, AgentDecision(0))
        } else if d.kind == vellum_engine::DecisionKind::ChooseObject {
            assert!(
                d.object_candidates()
                    .any(|slot| s.definition_name(&t, slot) == DOOMSDAY)
            );
            let c = agent.choose(obs, &d, AgentDecision(picks));
            let name = s.definition_name(&t, d.candidates.object(c).unwrap());
            assert_ne!(name, DOOMSDAY);
            assert_ne!(name, DARK_RITUAL);
            picks += 1;
            c
        } else {
            let answer = match d.kind {
                vellum_engine::DecisionKind::PlayOrDraw => Opt::Play,
                vellum_engine::DecisionKind::KeepOrMulligan if mulligans < 3 => {
                    mulligans += 1;
                    Opt::Mulligan
                }
                vellum_engine::DecisionKind::KeepOrMulligan => Opt::Keep,
                _ => panic!("unexpected opening decision"),
            };
            vellum_engine::Choice::at(d.candidates.options().position(|o| o == answer).unwrap())
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

/// In seed 17 the player waited until the opponent's turn to use all three fetch lands.
/// Cycling a Street Wraith accounts for the extra draw and the two life already spent.
fn fetch_position(lands: &'static [&'static str]) -> Scenario {
    const HAND: [&str; 7] = [
        THOUGHTSEIZE,
        PONDER,
        PONDER,
        EDGE_OF_AUTUMN,
        BRAINSTORM,
        DOOMSDAY,
        FORCE_OF_WILL,
    ];
    let mut owned = HAND.to_vec();
    owned.extend(lands);
    owned.push(STREET_WRAITH);
    Scenario::new("Fetching black mana for Doomsday on turn six")
        .at(6, P1, TurnStep::PrecombatMain)
        .life(P1, 18)
        .battlefield(P1, lands)
        .hand(P1, &HAND)
        .graveyard(P1, &[STREET_WRAITH])
        .library(P1, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .library(P0, &[ISLAND; 20])
}

#[test]
fn goldfish_fetches_to_cast_doomsday_before_passing() {
    let scenario = fetch_position(&[POLLUTED_DELTA, POLLUTED_DELTA, MARSH_FLATS]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut x = Scratch::new();
    s.count_land_played(P1);
    let mut agent = LongSearch::<Small>::new(&t, goldfish_settings(), 17);
    let mut at = AgentDecision(0);
    let mut sources = 0;
    let mut cast = false;
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => {
                assert_eq!(outcome, vellum_engine::Outcome::Win(P1));
                assert!(cast);
                assert_eq!(agent.prover_stats().completed, 1);
                return;
            }
            Step::Decide(d) => d,
        };
        assert!(s.turn().number() <= 8);
        let obs = observe(&s, &t, &mut x, d.decider);
        let c = if d.decider == P1 {
            let c = agent.choose(obs, &d, at);
            if at == AgentDecision(0) {
                assert!(agent.follows_plan(), "{:?}", agent.prover_stats());
                assert!(agent.prover_stats().worlds > 0);
            }
            if let Some(Opt::Object(slot)) = d.candidates.option(c)
                && d.prompt.purpose == vellum_engine::card::Purpose::Search
            {
                assert!(matches!(
                    s.definition_name(&t, slot),
                    UNDERGROUND_SEA | SWAMP
                ));
                sources += 1;
            }
            if let Some(Opt::Cast { slot, .. }) = d.candidates.option(c)
                && s.definition_name(&t, slot) == DOOMSDAY
            {
                assert_eq!(s.turn().number(), 6);
                assert_eq!(sources, 3);
                cast = true;
            }
            at = at.next();
            c
        } else {
            vellum_search::PassAgent.choose(obs, &d, at)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
}

#[test]
fn goldfish_does_not_plan_doomsday_with_only_two_black_sources() {
    let scenario = fetch_position(&[POLLUTED_DELTA, ISLAND, MARSH_FLATS]);
    let (t, mut s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    s.count_land_played(P1);
    let mut x = Scratch::new();
    let mut agent = LongSearch::<Small>::new(&t, goldfish_settings(), 17);
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("expected priority");
    };
    let c = agent.choose(observe(&s, &t, &mut x, P1), &d, AgentDecision(0));
    assert_eq!(agent.prover_stats().attempts, 1);
    assert_eq!(agent.prover_stats().proofs, 0);
    assert!(
        !matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. })
        if s.definition_name(&t, slot) == DOOMSDAY)
    );
}
