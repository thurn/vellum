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

fn prove(scenario: &Scenario) {
    vellum_scenario::run(&CARDS, scenario).unwrap_or_else(|error| panic!("{error}"));
}

/// Picks the five cards of a pile, then orders them top first.
const fn pile(cards: [&'static str; 5]) -> [Action; 9] {
    [
        ME.picks(cards[0]),
        ME.picks(cards[1]),
        ME.picks(cards[2]),
        ME.picks(cards[3]),
        ME.picks(cards[4]),
        ME.picks(cards[0]),
        ME.picks(cards[1]),
        ME.picks(cards[2]),
        ME.picks(cards[3]),
    ]
}

const FILLER: [&str; 5] = [PLAINS, MOUNTAIN, FOREST, TUNDRA, COUNTERSPELL];

#[test]
fn doomsday_flow_state_takes_two_of_the_top_three_with_an_instant_and_a_sorcery() {
    const PILE: [Action; 9] = pile(FILLER);
    const TWO: Scenario = Scenario::new("Ritual, Doomsday, a second Ritual, then Flow State")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, ISLAND, ISLAND])
        .hand(P0, &[DARK_RITUAL, DARK_RITUAL, DOOMSDAY, FLOW_STATE])
        .library(P0, &FILLER)
        .actions(&[
            ME.casts(DARK_RITUAL),
            Resolve,
            ME.casts(DOOMSDAY),
            Resolve,
            PILE[0],
            PILE[1],
            PILE[2],
            PILE[3],
            PILE[4],
            PILE[5],
            PILE[6],
            PILE[7],
            PILE[8],
            ME.has_cards(Zone::Library, 5),
            ME.has(Zone::Graveyard, DOOMSDAY, 1),
            ME.casts(DARK_RITUAL),
            Resolve,
            ME.has(Zone::Graveyard, DARK_RITUAL, 1),
            ME.casts(FLOW_STATE),
            Resolve,
            ME.picks(PLAINS),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
            ME.has_cards(Zone::Library, 3),
        ]);
    prove(&TWO);
}

#[test]
fn doomsday_flow_state_takes_what_is_left_of_a_short_library() {
    const SHORT: Scenario = Scenario::new("Flow State with two cards left and both types")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[FLOW_STATE])
        .graveyard(P0, &[DARK_RITUAL, DOOMSDAY])
        .library(P0, &[PLAINS, MOUNTAIN])
        .actions(&[
            ME.casts(FLOW_STATE),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
            ME.has_cards(Zone::Library, 0),
        ]);
    prove(&SHORT);
}

#[test]
fn doomsday_zero_mana_cyclers_empty_the_pile_and_thassas_oracle_wins() {
    const CRACK: Scenario =
        Scenario::new("Cycle five cards with the Oracle's trigger on the stack")
            .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
            .hand(
                P0,
                &[
                    THASSAS_ORACLE,
                    STREET_WRAITH,
                    STREET_WRAITH,
                    STREET_WRAITH,
                    EDGE_OF_AUTUMN,
                    EDGE_OF_AUTUMN,
                ],
            )
            .library(P0, &[ISLAND; 5])
            .actions(&[
                ME.casts(THASSAS_ORACLE),
                Resolve,
                ME.activates(STREET_WRAITH, 0),
                ME.activates(STREET_WRAITH, 0),
                ME.activates(STREET_WRAITH, 0),
                ME.life(14),
                ME.activates(EDGE_OF_AUTUMN, 1),
                ME.picks(SWAMP),
                ME.activates(EDGE_OF_AUTUMN, 1),
                ME.picks(SWAMP),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.has_cards(Zone::Library, 0),
                Resolve,
                wins(ME),
            ]);
    const FIZZLE: Scenario = Scenario::new("Edge of Autumn cast with five lands finds nothing")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[EDGE_OF_AUTUMN])
        .library(P0, &[PLAINS, ISLAND])
        .actions(&[
            ME.casts(EDGE_OF_AUTUMN),
            Resolve,
            ME.has_cards(Zone::Battlefield, 5),
            ME.has_cards(Zone::Library, 2),
        ]);
    prove(&CRACK);
    prove(&FIZZLE);
}

#[test]
fn doomsday_personal_tutor_puts_doomsday_on_top_and_consider_keeps_or_bins_it() {
    const LIBRARY: [&str; 4] = [PLAINS, DOOMSDAY, MOUNTAIN, FOREST];
    const KEEP: Scenario = Scenario::new("Consider keeps the tutored Doomsday and draws it")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[PERSONAL_TUTOR, CONSIDER])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(PERSONAL_TUTOR),
            Resolve,
            ME.picks_up_to(DOOMSDAY),
            ME.library_top(&[DOOMSDAY]),
            ME.casts(CONSIDER),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, DOOMSDAY, 1),
        ]);
    const BIN: Scenario = Scenario::new("Consider bins the tutored Doomsday")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[PERSONAL_TUTOR, CONSIDER])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(PERSONAL_TUTOR),
            Resolve,
            ME.picks_up_to(DOOMSDAY),
            ME.casts(CONSIDER),
            Resolve,
            ME.picks_up_to(DOOMSDAY),
            ME.has(Zone::Graveyard, DOOMSDAY, 1),
            ME.has_cards(Zone::Hand, 1),
        ]);
    prove(&KEEP);
    prove(&BIN);
}

#[test]
fn doomsday_flusterstorm_with_three_spells_before_it_makes_four_taxes() {
    const WAR: Scenario = Scenario::new("Flusterstorm copies tax Force of Negation")
        .battlefield(P0, &[SWAMP, SWAMP, ISLAND])
        .hand(P0, &[DARK_RITUAL, DOOMSDAY, FLUSTERSTORM])
        .library(P0, &FILLER)
        .battlefield(P1, &[ISLAND; 7])
        .hand(P1, &[FORCE_OF_NEGATION])
        .actions(&[
            ME.casts(DARK_RITUAL),
            Resolve,
            ME.casts(DOOMSDAY),
            ME.passes(),
            THEM.casts(FORCE_OF_NEGATION),
            ME.casts(FLUSTERSTORM),
            ME.targets(FORCE_OF_NEGATION),
            Resolve,
            ME.targets(FORCE_OF_NEGATION),
            ME.targets(FORCE_OF_NEGATION),
            ME.targets(FORCE_OF_NEGATION),
            stack(6),
            Resolve,
            THEM.no(),
            THEM.has(Zone::Graveyard, FORCE_OF_NEGATION, 1),
        ]);
    prove(&WAR);
}

#[test]
fn doomsday_voice_of_victory_stops_every_counterspell_on_the_controllers_turn() {
    const VOICE: &str = VOICE_OF_VICTORY;
    const PILE: [Action; 9] = pile(FILLER);
    const LOCK: Scenario = Scenario::new("The opponent cannot answer Doomsday on our turn")
        .battlefield(P0, &[VOICE, SWAMP, SWAMP])
        .hand(P0, &[DARK_RITUAL, DOOMSDAY])
        .library(P0, &FILLER)
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[FORCE_OF_WILL, FORCE_OF_NEGATION, FLUSTERSTORM])
        .actions(&[
            ME.casts(DARK_RITUAL),
            // Nobody can respond, so the opponent is never given priority with the spell.
            Resolve,
            ME.has(Zone::Graveyard, DARK_RITUAL, 1),
            ME.casts(DOOMSDAY),
            Resolve,
            PILE[0],
            PILE[1],
            PILE[2],
            PILE[3],
            PILE[4],
            PILE[5],
            PILE[6],
            PILE[7],
            PILE[8],
            ME.has(Zone::Graveyard, DOOMSDAY, 1),
        ]);
    const UNLOCK: Scenario = Scenario::new("The opponent answers on their own turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[VOICE, ISLAND, ISLAND])
        .hand(P0, &[FLUSTERSTORM])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[PONDER])
        .actions(&[
            THEM.casts(PONDER),
            ME.casts(FLUSTERSTORM),
            ME.targets(PONDER),
            Resolve,
            THEM.no(),
            THEM.has(Zone::Graveyard, PONDER, 1),
        ]);
    const BEATDOWN: Scenario =
        Scenario::new("Voice of Victory's Warriors are sacrificed at the end")
            .battlefield(P0, &[VOICE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VOICE),
                Resolve,
                ME.attacking(WARRIOR_TOKEN, 2),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(WARRIOR_TOKEN, 0),
                THEM.life(17),
            ]);
    prove(&LOCK);
    prove(&UNLOCK);
    prove(&BEATDOWN);
}

const WARRIOR_TOKEN: &str = "Warrior Token";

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

/// Whether the Doomsday mirror of game `seed`, dealt as `just play greedy greedy --deck
/// legacy-doomsday` deals it and played by the rollout policy with `rules` on both seats,
/// casts Doomsday before it ends or reaches 3,000 decisions.
fn mirror_casts_doomsday(seed: u64, rules: Rules) -> bool {
    let deck = named("legacy-doomsday").unwrap();
    let t = GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [deck.list, deck.list],
        [deck.sideboard, deck.sideboard],
    )
    .unwrap();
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

/// Seat 0 with Underground Sea, Underground Sea and Swamp, holding Dark Ritual,
/// Doomsday, Brainstorm and an Island, so the prover builds a pile this turn and cracks it with
/// Brainstorm next turn. Seat 1 controls two Islands and `creatures`, and holds two Islands,
/// shown to seat 0 so every world the plan check deals holds them.
fn pile_against_creatures(creatures: &'static [&'static str]) -> Scenario {
    const LANDS: [&str; 3] = [UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP];
    const HAND: [&str; 3] = [DARK_RITUAL, DOOMSDAY, BRAINSTORM];
    let mut owned = LANDS.to_vec();
    owned.extend(HAND);
    let mut theirs = vec![ISLAND, ISLAND];
    theirs.extend(creatures);
    Scenario::new("Doomsday for next turn against creatures")
        .battlefield(P0, &LANDS)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .battlefield(P1, theirs.leak())
        .hand(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// Whether the champion with `prove` and `goals` adopts one of the prover's plans at the first
/// decision of `scenario`, with seat 1's hand revealed to seat 0.
fn adopts_plan(scenario: &Scenario) -> bool {
    use vellum_engine::event::Sink;
    use vellum_engine::{Slot, Zone, ZoneKey};
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let held = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| held.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    let mut x = Scratch::new();
    let Step::Decide(d): Step<Small> = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(d.decider, P0);
    let settings = Settings {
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
    };
    let mut agent = LongSearch::new(&t, settings, 3);
    agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    agent.follows_plan()
}

/// The prover answers every opponent decision with a pass, so it proves a pile built this turn
/// and cracked next turn even when the opponent's creatures will attack in between. Doomsday
/// halves seat 0's life from 20 to 10, and two Craw Wurms deal 12 before its turn comes: the
/// plan check plays the opponent's attack and drops the plan. Against Grizzly Bears, whose 2
/// damage leaves it at 8, the plan survives the attack and is adopted.
#[test]
fn the_plan_check_drops_a_pile_the_opponents_attack_kills() {
    assert!(
        adopts_plan(&pile_against_creatures(&[GRIZZLY_BEARS])),
        "dropped a plan that survives the attack, so the test shows nothing"
    );
    assert!(
        !adopts_plan(&pile_against_creatures(&[CRAW_WURM, CRAW_WURM])),
        "adopted a plan whose caster dies to the attack before it wins"
    );
}
