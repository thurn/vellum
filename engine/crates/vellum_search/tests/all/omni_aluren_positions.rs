//! Positions from the Legacy Omni-Aluren deck (`decks::LEGACY_OMNI_ALUREN`), each with the play a
//! strong player makes, and what the agents play there today.
//!
//! The deck wins with a loop: Acererak the Archlich cast for free again and again through Aluren
//! or Omniscience, each cast venturing into Lost Mine of Phandelver, whose Dark Pool drains the
//! opponent for 1. A win takes about 80 casts, which a search that scores each decision within
//! its per-decision budget cannot see the end of. This suite measures how the agents play the
//! deck: assembling the loop's pieces, running it, not running it into an empty library, and
//! answering the opponent's pieces. Each position records the champion's current answer, so a
//! change that teaches the agents the deck shows here as a position moving from wrong to right.

use vellum_cards::CARDS;
use vellum_cards::decks::{LEGACY_JESKAI_CONTROL, LEGACY_OMNI_ALUREN};
use vellum_cards::names::{
    ACERERAK_THE_ARCHLICH, ALUREN, ATRAXA_GRAND_UNIFIER, BOSEIJU_WHO_ENDURES, BRAINSTORM,
    FORCE_OF_NEGATION, FORCE_OF_WILL, FOREST, ISLAND, LOST_MINE_OF_PHANDELVER, OMNISCIENCE,
    POLLUTED_DELTA, PONDER, SHOW_AND_TELL, STOCK_UP, SWAMP, TROPICAL_ISLAND, VEIL_OF_SUMMER,
};
use vellum_engine::card::ShortcutDef;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{
    Choice, Decision, Format, GameTable, Observation, Opt, Scratch, Step, observe,
};
use vellum_scenario::Live;
use vellum_scenario::prelude::*;
use vellum_search::shortcut;
use vellum_search::{
    APP_OPPONENT, Agent, AgentDecision, ExpertAgent, GreedyAgent, LongSearch, Settings,
};

/// The seed of the champion's search.
const SEED: u64 = 7;

/// The engine steps the champion searches each position with: far below the app's 30M, so the
/// suite runs in seconds in a test build, and the same on every machine.
const WORK: u64 = 400_000;

/// A library long enough for the loop to win: it draws a card each time it completes the
/// dungeon, once for each point of life it drains.
const DEEP: [&str; 30] = [ISLAND; 30];

/// The play a position calls for, as a test of the chosen candidate.
#[derive(Clone, Copy, Debug)]
enum Want {
    /// Cast this card.
    Cast(&'static str),
    /// Anything but casting this card.
    Not(&'static str),
    /// Pick the candidate that is this card.
    Pick(&'static str),
    /// Pick none of these cards.
    Keep(&'static [&'static str]),
    /// Activate an ability of this card.
    Activate(&'static str),
}

/// One position: a scenario, the actions that lead to the decision, the kind of action that
/// decision takes, the right play, and whether the champion plays it at [`WORK`] today.
struct Position {
    scenario: Scenario,
    setup: Vec<Action>,
    next: Action,
    want: Want,
    /// Whether the champion, searching with [`SEED`], plays it right today.
    champion: bool,
}

const fn free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

const fn room(name: &'static str) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Named { name })
}

/// Three casts of Acererak through Aluren with an empty library: into Lost Mine of
/// Phandelver's Cave Entrance, Mine Tunnels and Dark Pool. The next venture enters Temple of
/// Dumathoin, whose draw from the empty library loses the game.
const TO_DARK_POOL: [Action; 15] = [
    free(ACERERAK_THE_ARCHLICH),
    Resolve,
    Resolve,
    room(LOST_MINE_OF_PHANDELVER),
    Resolve,
    free(ACERERAK_THE_ARCHLICH),
    Resolve,
    Resolve,
    room("Mine Tunnels"),
    Resolve,
    free(ACERERAK_THE_ARCHLICH),
    Resolve,
    Resolve,
    room("Dark Pool"),
    Resolve,
];

/// Positions where the agent runs its own shortcut or puts it into play.
fn own_positions() -> Vec<Position> {
    let main = Scenario::setup()
        .at(3, P0, TurnStep::PrecombatMain)
        .library(P0, &DEEP)
        .library(P1, &DEEP);
    vec![
        Position {
            scenario: main
                .titled("Aluren in play and Acererak in hand: run the loop")
                .battlefield(P0, &[ALUREN, TROPICAL_ISLAND, SWAMP])
                .hand(P0, &[ACERERAK_THE_ARCHLICH, ISLAND]),
            setup: vec![],
            next: ME.passes(),
            want: Want::Cast(ACERERAK_THE_ARCHLICH),
            champion: true,
        },
        Position {
            scenario: main
                .titled("Omniscience in play and Acererak in hand: run the loop")
                .battlefield(P0, &[OMNISCIENCE, TROPICAL_ISLAND])
                .hand(P0, &[ACERERAK_THE_ARCHLICH, ATRAXA_GRAND_UNIFIER]),
            setup: vec![],
            next: ME.passes(),
            want: Want::Cast(ACERERAK_THE_ARCHLICH),
            // A line that casts Atraxa first ends in the same shortcut win, so the search's
            // values tie; the root's shortcut rule is what picks the loop itself.
            champion: true,
        },
        Position {
            scenario: main
                .titled("Show and Tell with Omniscience and Acererak: cast Show and Tell")
                .battlefield(P0, &[TROPICAL_ISLAND, ISLAND, SWAMP])
                .hand(P0, &[SHOW_AND_TELL, OMNISCIENCE, ACERERAK_THE_ARCHLICH]),
            setup: vec![],
            next: ME.passes(),
            want: Want::Cast(SHOW_AND_TELL),
            // The search alone plays Acererak instead, as its rollouts reach the same shortcut either
            // way; the root's shortcut rule looks ahead through Show and Tell and answers it.
            champion: true,
        },
        Position {
            scenario: main
                .titled("Show and Tell resolving: put in Omniscience, not Atraxa")
                .battlefield(P0, &[TROPICAL_ISLAND, ISLAND, SWAMP])
                .hand(
                    P0,
                    &[
                        SHOW_AND_TELL,
                        OMNISCIENCE,
                        ACERERAK_THE_ARCHLICH,
                        ATRAXA_GRAND_UNIFIER,
                    ],
                ),
            setup: vec![ME.casts(SHOW_AND_TELL), Resolve],
            next: ME.picks_up_to(OMNISCIENCE),
            want: Want::Pick(OMNISCIENCE),
            champion: true,
        },
        Position {
            scenario: main
                .titled("Show and Tell resolving: put in Aluren, not Acererak")
                .battlefield(P0, &[TROPICAL_ISLAND, ISLAND, SWAMP])
                .hand(P0, &[SHOW_AND_TELL, ALUREN, ACERERAK_THE_ARCHLICH]),
            setup: vec![ME.casts(SHOW_AND_TELL), Resolve],
            next: ME.picks_up_to(ALUREN),
            want: Want::Pick(ALUREN),
            champion: true,
        },
    ]
}

/// Positions where the agent casts its pieces, digs for them with Stock Up, or stops its loop.
fn digging_positions() -> Vec<Position> {
    let main = Scenario::setup()
        .at(3, P0, TurnStep::PrecombatMain)
        .library(P0, &DEEP)
        .library(P1, &DEEP);
    vec![
        Position {
            scenario: main
                .titled("Aluren into Force of Will, with Veil of Summer to back it: cast Aluren")
                .battlefield(
                    P0,
                    &[FOREST, FOREST, TROPICAL_ISLAND, TROPICAL_ISLAND, FOREST],
                )
                .hand(P0, &[ALUREN, VEIL_OF_SUMMER, ACERERAK_THE_ARCHLICH])
                .battlefield(P1, &[ISLAND, ISLAND])
                .hand(P1, &[FORCE_OF_WILL, BRAINSTORM]),
            setup: vec![],
            next: ME.passes(),
            want: Want::Cast(ALUREN),
            champion: true,
        },
        Position {
            scenario: main
                .titled("Stock Up with Aluren in hand finds Acererak: take it")
                .battlefield(P0, &[TROPICAL_ISLAND, ISLAND, ISLAND])
                .hand(P0, &[STOCK_UP, ALUREN, PONDER])
                .library(
                    P0,
                    &[
                        ISLAND,
                        POLLUTED_DELTA,
                        ACERERAK_THE_ARCHLICH,
                        FOREST,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                    ],
                ),
            setup: vec![ME.casts(STOCK_UP), Resolve],
            next: ME.picks(ACERERAK_THE_ARCHLICH),
            want: Want::Pick(ACERERAK_THE_ARCHLICH),
            // The search alone takes Forest first, as its rollouts take Acererak afterwards
            // either way; the root's shortcut rule takes the piece.
            champion: true,
        },
        Position {
            scenario: main
                .titled("At Dark Pool with an empty library: don't venture into the Temple")
                .battlefield(P0, &[ALUREN, TROPICAL_ISLAND])
                .hand(P0, &[ACERERAK_THE_ARCHLICH])
                .library(P0, &[]),
            setup: TO_DARK_POOL.to_vec(),
            next: ME.passes(),
            want: Want::Not(ACERERAK_THE_ARCHLICH),
            champion: true,
        },
    ]
}

/// Positions where the agent chooses which cards Brainstorm puts back.
fn brainstorm_positions() -> Vec<Position> {
    let main = Scenario::setup()
        .at(3, P0, TurnStep::PrecombatMain)
        .library(P0, &DEEP)
        .library(P1, &DEEP);
    vec![
        Position {
            scenario: main
                .titled("Brainstorm with Aluren in hand and Acererak drawn: keep both")
                .battlefield(P0, &[TROPICAL_ISLAND])
                .hand(P0, &[BRAINSTORM, ALUREN])
                .library(
                    P0,
                    &[
                        ACERERAK_THE_ARCHLICH,
                        ISLAND,
                        POLLUTED_DELTA,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                    ],
                ),
            setup: vec![ME.casts(BRAINSTORM), Resolve],
            next: ME.picks(ISLAND),
            want: Want::Keep(&[ALUREN, ACERERAK_THE_ARCHLICH]),
            // The search puts Acererak back on top, where it is drawn next turn, and values the
            // two lines alike; the rollout policy's shortcut rule, which keeps pieces, does not
            // answer the root.
            champion: true,
        },
        Position {
            scenario: main
                .titled("Brainstorm with Aluren in hand and no Acererak drawn: keep Aluren")
                .battlefield(P0, &[TROPICAL_ISLAND])
                .hand(P0, &[BRAINSTORM, ALUREN])
                .library(
                    P0,
                    &[
                        ISLAND,
                        POLLUTED_DELTA,
                        FOREST,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                        ISLAND,
                    ],
                ),
            setup: vec![ME.casts(BRAINSTORM), Resolve],
            next: ME.picks(ISLAND),
            want: Want::Keep(&[ALUREN]),
            champion: true,
        },
    ]
}

/// Positions where the opponent assembles their shortcut and the agent can answer it.
fn their_positions() -> Vec<Position> {
    let main = Scenario::setup()
        .at(3, P0, TurnStep::PrecombatMain)
        .library(P0, &DEEP)
        .library(P1, &DEEP);
    vec![
        Position {
            scenario: Scenario::setup()
                .at(3, P1, TurnStep::PrecombatMain)
                .library(P0, &DEEP)
                .library(P1, &DEEP)
                .titled("The opponent's Show and Tell with Omniscience to put in: Force it")
                .battlefield(P0, &[TROPICAL_ISLAND])
                .hand(P0, &[FORCE_OF_WILL, BRAINSTORM, FOREST])
                .battlefield(P1, &[ISLAND, ISLAND, SWAMP])
                .hand(P1, &[SHOW_AND_TELL, OMNISCIENCE, ACERERAK_THE_ARCHLICH]),
            setup: vec![THEM.casts(SHOW_AND_TELL)],
            next: ME.passes(),
            want: Want::Cast(FORCE_OF_WILL),
            champion: true,
        },
        Position {
            scenario: main
                .titled("The opponent's Aluren with Acererak in hand: channel Boseiju at it")
                .battlefield(P0, &[FOREST, TROPICAL_ISLAND])
                .hand(P0, &[BOSEIJU_WHO_ENDURES])
                .battlefield(P1, &[ALUREN, ISLAND])
                .hand(P1, &[ACERERAK_THE_ARCHLICH]),
            setup: vec![],
            next: ME.passes(),
            want: Want::Activate(BOSEIJU_WHO_ENDURES),
            champion: true,
        },
        Position {
            scenario: Scenario::setup()
                .at(3, P1, TurnStep::PrecombatMain)
                .library(P0, &DEEP)
                .library(P1, &DEEP)
                .titled("The opponent casts Aluren with Acererak in hand: Force of Negation it")
                .hand(P0, &[FORCE_OF_NEGATION, BRAINSTORM])
                .battlefield(P1, &[FOREST, FOREST, TROPICAL_ISLAND, TROPICAL_ISLAND])
                .hand(P1, &[ALUREN, ACERERAK_THE_ARCHLICH]),
            setup: vec![THEM.casts(ALUREN)],
            next: ME.passes(),
            want: Want::Cast(FORCE_OF_NEGATION),
            champion: true,
        },
    ]
}

fn positions() -> Vec<Position> {
    let mut all = own_positions();
    all.extend(digging_positions());
    all.extend(brainstorm_positions());
    all.extend(their_positions());
    all
}

/// The position's decision, after its setup.
fn decide(p: &Position) -> (Live, Decision) {
    let mut live = Live::new(&CARDS, &p.scenario).unwrap();
    for &action in &p.setup {
        live.act(action)
            .unwrap_or_else(|e| panic!("{}: {action:?}: {e}", p.scenario.name));
    }
    let Ok(Step::Decide(d)) = live.position(p.next) else {
        panic!("{}: no decision", p.scenario.name);
    };
    assert_eq!(d.player, P0, "{}", p.scenario.name);
    (live, d)
}

/// Whether `c` is the play `want` asks for.
fn right(live: &Live, d: &Decision, c: Choice, want: Want) -> bool {
    let option = d.candidates.option(c);
    let name = live.name_of(d, c);
    match want {
        Want::Cast(card) => matches!(option, Some(Opt::Cast { .. })) && name == Some(card),
        Want::Not(card) => !(matches!(option, Some(Opt::Cast { .. })) && name == Some(card)),
        Want::Pick(card) => name == Some(card),
        Want::Keep(cards) => name.is_none_or(|n| !cards.contains(&n)),
        Want::Activate(card) => matches!(option, Some(Opt::Activate { .. })) && name == Some(card),
    }
}

fn champion(live: &Live, d: &Decision) -> Choice {
    let settings = Settings {
        family: APP_OPPONENT,
        work: WORK,
        threads: 1,
        miniature: None,
    };
    let mut agent = LongSearch::new(live.table(), settings, SEED);
    agent.choose(
        Observation::new(live.state(), d.decider),
        d,
        AgentDecision(0),
    )
}

/// Every position's decision is reached, and the right play is one of its candidates.
#[test]
fn omni_aluren_positions_offer_the_right_play() {
    for p in positions() {
        let (live, d) = decide(&p);
        assert!(
            (0..d.len()).any(|i| right(&live, &d, Choice(i as u16), p.want)),
            "{}: {:?} is not offered",
            p.scenario.name,
            p.want
        );
    }
}

/// The champion plays at least as many positions right as its record says. A change that
/// plays more of them right should set their `champion` to true.
#[test]
fn omni_aluren_positions_champion_record() {
    let (mut played, mut recorded) = (0, 0);
    let mut changed = Vec::new();
    for p in positions() {
        let (live, d) = decide(&p);
        let c = champion(&live, &d);
        let now = right(&live, &d, c, p.want);
        played += usize::from(now);
        recorded += usize::from(p.champion);
        if now != p.champion {
            changed.push(format!(
                "{}: {} where the record says {}, playing {:?} {:?}",
                p.scenario.name,
                now,
                p.champion,
                d.candidates.option(c),
                live.name_of(&d, c),
            ));
        }
    }
    assert!(
        played >= recorded,
        "the champion plays {played} positions right, the record {recorded}:\n{}",
        changed.join("\n")
    );
}

/// The position of `own_positions` or `digging_positions` titled `title`.
fn titled(title: &str) -> Position {
    (positions().into_iter())
        .find(|p| p.scenario.name == title)
        .unwrap_or_else(|| panic!("no position titled {title}"))
}

/// `shortcut::winning`'s answer at position `p`, and the engine work its trial runs counted.
fn winning_at(p: &Position) -> (Live, Decision, Option<Choice>, u64) {
    let (live, d) = decide(p);
    let shortcuts: Vec<&'static ShortcutDef> = live.table().shortcuts().collect();
    let mut x = Scratch::new();
    let c = shortcut::winning(live.table(), live.state(), &d, &shortcuts, None, &mut x);
    (live, d, c, x.counts.decision_work())
}

/// The game of the Omni-Aluren deck keeps Acererak's shortcut entry, and a game of decks that hold
/// none of a shortcut's pieces keeps none.
#[test]
fn a_game_keeps_the_shortcut_entries_of_its_cards() {
    let omni = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [LEGACY_OMNI_ALUREN, LEGACY_JESKAI_CONTROL],
    )
    .unwrap();
    let kept: Vec<&str> = omni.shortcuts().map(|c| c.card).collect();
    assert_eq!(kept, [ACERERAK_THE_ARCHLICH]);
    let control = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [LEGACY_JESKAI_CONTROL, LEGACY_JESKAI_CONTROL],
    )
    .unwrap();
    assert_eq!(control.shortcuts().count(), 0);
}

/// With Aluren in play and Acererak in hand, the trial run of Acererak's loop wins, so
/// `shortcut::winning` answers with the Acererak cast, and its trial's work is counted in the
/// asking scratch.
#[test]
fn winning_casts_acererak_with_aluren_in_play() {
    let p = titled("Aluren in play and Acererak in hand: run the loop");
    let (live, d, c, work) = winning_at(&p);
    let c = c.expect("the loop wins");
    assert!(right(&live, &d, c, Want::Cast(ACERERAK_THE_ARCHLICH)));
    assert!(work > 0, "the trial's engine work is counted");
}

/// At Dark Pool with an empty library, the next venture draws from the empty library, so the
/// loop loses and `shortcut::winning` has no answer.
#[test]
fn winning_has_no_answer_at_dark_pool_with_an_empty_library() {
    let p = titled("At Dark Pool with an empty library: don't venture into the Temple");
    let (_, _, c, work) = winning_at(&p);
    assert_eq!(c, None);
    assert!(work > 0, "the trial's engine work is counted");
}

/// The expert's first rule is the shortcut rule: with Aluren in play and Acererak in hand, it casts
/// Acererak.
#[test]
fn the_expert_casts_acererak_with_aluren_in_play() {
    let p = titled("Aluren in play and Acererak in hand: run the loop");
    let (live, d) = decide(&p);
    let mut expert = ExpertAgent::new(live.table(), SEED);
    let c = expert.choose(
        Observation::new(live.state(), d.decider),
        &d,
        AgentDecision(0),
    );
    assert!(right(&live, &d, c, Want::Cast(ACERERAK_THE_ARCHLICH)));
}

/// On a paused spell resolution observed through `observe`, the preview state holds the
/// resolving spell in the stack zone with no stack entry and `Pending::None`. `GreedyAgent`
/// runs the shortcut rule on that preview and must not advance it into `assert_sound`.
#[test]
fn greedy_answers_a_paused_spell_resolution_with_shortcut_in_hand() {
    let p = titled("Show and Tell resolving: put in Omniscience, not Atraxa");
    let (live, d) = decide(&p);
    let mut scratch = Scratch::new();
    let obs = observe(live.state(), live.table(), &mut scratch, d.decider);
    let mut greedy = GreedyAgent::new(live.table());
    let c = greedy.choose(obs, &d, AgentDecision(0));
    assert!(d.candidates.option(c).is_some());
}

/// With Aluren in play, Acererak back in hand and the room ability of its first venture on the
/// stack, the greedy agent lets the room resolve before it casts Acererak again. The shortcut rule
/// keeps no record of a run, so a rule that cast again here would cast above every room the
/// loop puts on the stack, and none would ever resolve, until the turn passed its decision
/// budget.
#[test]
fn greedy_lets_its_room_resolve_before_casting_acererak_again() {
    let p = Position {
        scenario: Scenario::setup()
            .at(3, P0, TurnStep::PrecombatMain)
            .library(P0, &DEEP)
            .library(P1, &DEEP)
            .titled("Aluren in play and Cave Entrance on the stack: let it resolve")
            .battlefield(P0, &[ALUREN, TROPICAL_ISLAND, SWAMP])
            .hand(P0, &[ACERERAK_THE_ARCHLICH, ISLAND]),
        setup: TO_DARK_POOL[..4].to_vec(),
        next: ME.passes(),
        want: Want::Not(ACERERAK_THE_ARCHLICH),
        champion: true,
    };
    let (live, d) = decide(&p);
    assert!(
        (0..d.len()).any(|i| right(
            &live,
            &d,
            Choice(i as u16),
            Want::Cast(ACERERAK_THE_ARCHLICH)
        )),
        "Acererak can be cast again"
    );
    assert!(!live.state().stack().is_empty(), "the room is on the stack");
    let mut greedy = GreedyAgent::new(live.table());
    let c = greedy.choose(
        Observation::new(live.state(), d.decider),
        &d,
        AgentDecision(0),
    );
    assert!(right(&live, &d, c, p.want), "{:?}", d.candidates.option(c));
}
