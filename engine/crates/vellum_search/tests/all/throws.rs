//! Throwing a card onto the battlefield, as Chaos Orb does: where the agents aim, when they
//! use the card, and that a search answers a throw's questions without comparing the answers.

use vellum_cards::{CARDS, names};
use vellum_engine::card::throw::{AIMS, Mat};
use vellum_engine::card::{
    Ability, Amount, CardDef, CardShape, Colors, Effect, Face, Filter, LayerSpec, Modification,
    Objects, Part, Protection, Purpose, Recipients, Throw, Types,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Large, Layout, Opt, Profile, Replay,
    Scratch, Seat, Small, State, Step, TurnStep, apply, next, observe, throw_mat,
};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario, position_in};
use vellum_search::{
    Agent, AgentDecision, Budget, ExpertAgent, GreedyAgent, LongSearch, Mcts, Search, Settings,
    Sight,
};

const ORB: &str = names::CHAOS_ORB;
const LANDS: &[&str] = &[names::PLAINS; 20];
const READY: &[&str] = &[ORB, names::PLAINS];

/// P0 may activate the Orb in their main phase.
const fn orb() -> Scenario {
    Scenario::new("A card to throw")
        .at(5, P0, TurnStep::PrecombatMain)
        .battlefield(P0, READY)
        .library(P0, LANDS)
        .library(P1, LANDS)
}

fn mcts<L: Layout>(t: &GameTable, seed: u64) -> Mcts<L> {
    let budget = Budget {
        iterations: 200,
        trees: 1,
        parallel: false,
    };
    Mcts::new(t, Sight::Omniscient, budget, seed)
}

fn long<L: Layout>(t: &GameTable, family: &str, seed: u64) -> LongSearch<L> {
    let settings = Settings {
        family: family.parse().unwrap(),
        work: 60_000,
        threads: 1,
        miniature: None,
    };
    LongSearch::new(t, settings, seed)
}

const FIXED: &str = "pimc2/hidden/rollout/tuned";
const RESAMPLED: &str = "ismcts2/hidden/rollout/tuned";
const TURN: &str = "turnbudget72/hidden/rollout/tuned";

/// The agents that work out where to throw.
fn agents<L: Layout>(t: &GameTable) -> Vec<(&'static str, Box<dyn Agent<L>>)> {
    vec![
        ("mcts", Box::new(mcts(t, 3))),
        (FIXED, Box::new(long(t, FIXED, 3))),
        ("expert", Box::new(ExpertAgent::new(t, 3))),
    ]
}

fn decide<L: Layout>(t: &GameTable, s: &mut State<L>) -> Decision<L> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
    }
}

fn start<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> (GameTable, State<L>, Decision<L>) {
    let (t, mut s) = position_in(cards, scenario).unwrap();
    s.set_profile(Profile::SMART);
    let d = decide(&t, &mut s);
    (t, s, d)
}

fn take<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    wanted: impl Fn(Opt<L>) -> bool,
) {
    let c = (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c).is_some_and(&wanted))
        .expect("the option is offered");
    apply(s, t, &mut Scratch::new(), &mut Replay, c);
}

fn uses<L: Layout>(opt: Opt<L>) -> bool {
    matches!(opt, Opt::Activate { .. } | Opt::Cast { .. })
}

/// Makes an agent for a game.
type New<'a> = &'a dyn Fn(&GameTable) -> Box<dyn Agent>;

/// Where a throw was aimed: whose mat, and the point on it.
type Aimed = (Seat, (i32, i32));

/// Uses the one card P0 can use, and has `agent` answer the throw's questions.
fn aimed<L: Layout>(t: &GameTable, s: &State<L>, agent: &mut dyn Agent<L>) -> Aimed {
    let mut s = s.clone();
    let mut d = decide(t, &mut s);
    take(t, &mut s, &d, uses);
    let (mut player, mut cell) = (None, None);
    loop {
        d = decide(t, &mut s);
        if d.kind == DecisionKind::Priority {
            take(t, &mut s, &d, |o| o == Opt::Pass);
            continue;
        }
        let mut x = Scratch::new();
        let obs = observe(&s, t, &mut x, d.decider);
        let c = agent.choose(obs, &d, AgentDecision(0));
        match (d.prompt.purpose, d.prompt.part) {
            (Purpose::ChoosePlayer, _) => {
                let Some(Opt::Player(seat)) = d.candidates.option(c) else {
                    panic!("a player")
                };
                player = Some(seat);
            }
            (Purpose::Throw, Part::Pick) => cell = d.candidates.object(c),
            (Purpose::Throw, Part::Aim) => {
                let mat = throw_mat(obs.shown(), t, d.about);
                let picked = cell.unwrap_or(mat[0]);
                let cell = mat.iter().position(|&slot| slot == picked).unwrap();
                let (x, y) = Mat::new(mat.len() as u16).center(cell as u16);
                let aim = AIMS[usize::from(c.index())];
                let seat = obs.controller(picked);
                assert!(player.is_none_or(|p| p == seat));
                return (seat, (x + aim.x, y + aim.y));
            }
            other => panic!("not a throw's question: {other:?}"),
        }
        apply(&mut s, t, &mut Scratch::new(), &mut Replay, c);
    }
}

/// The point halfway between two cells of a mat of `cards` cards.
fn between(cards: u16, a: u16, b: u16) -> (i32, i32) {
    let mat = Mat::new(cards);
    let ((ax, ay), (bx, by)) = (mat.center(a), mat.center(b));
    (i32::midpoint(ax, bx), i32::midpoint(ay, by))
}

const ANGEL: &str = names::SERRA_ANGEL;
const SMALL: &str = names::MEMNITE;

/// Two rows of five. The four Angels at the left share a corner, and the card worth most of
/// all lies alone at the right.
#[test]
fn the_orb_is_aimed_at_the_corner_of_four_good_permanents() {
    const MAT: &[&str] = &[
        ANGEL,
        ANGEL,
        SMALL,
        SMALL,
        names::SHIVAN_DRAGON,
        ANGEL,
        ANGEL,
        SMALL,
        SMALL,
        SMALL,
    ];
    let (t, s, _) = start::<Small>(&CARDS, &orb().battlefield(P1, MAT));
    for (name, mut agent) in agents(&t) {
        let aim = aimed(&t, &s, &mut *agent);
        assert_eq!(aim, (P1, between(10, 0, 6)), "{name}");
    }
}

/// The deterministic rollout policy aims at the center of the most valuable card instead.
#[test]
fn a_rollout_aims_at_the_center_of_the_most_valuable_permanent() {
    const MAT: &[&str] = &[SMALL, ANGEL, SMALL, names::SHIVAN_DRAGON];
    let (t, s, _) = start::<Small>(&CARDS, &orb().battlefield(P1, MAT));
    let aim = aimed(&t, &s, &mut GreedyAgent::new(&t));
    assert_eq!(aim, (P1, Mat::new(4).center(3)));
}

const fn creature(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: CardShape::Single,
        faces,
        tokens: &[],
    }
}

const fn body(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static SMALL_BODY: CardDef = creature("Test Small", &[const { body(2, 2) }]);
static MIDDLE_BODY: CardDef = creature("Test Middle", &[const { body(3, 3) }]);
static LARGE_BODY: CardDef = creature("Test Large", &[const { body(6, 6) }]);
static SHIELDED_BODY: CardDef = creature(
    "Test Shielded",
    &[Face {
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        })],
        ..body(5, 3)
    }],
);
/// "Flip this onto the battlefield. It deals 3 damage to each creature it touches. Tap those
/// creatures."
static STAR: CardDef = CardDef {
    name: "Test Star",
    shape: CardShape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        colors: Colors::RED,
        abilities: &[Ability::spell().effect(&Effect::Throw(&Throw {
            onto: Filter::Types(Types::CREATURE),
            hit: &[
                Effect::DealDamage {
                    to: Recipients::Permanents(Objects::Those),
                    amount: Amount::Fixed(3),
                },
                Effect::Tap(Objects::Those),
            ],
        }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static STAR_CARDS: CardTable = CardTable::new(&[
    &SMALL_BODY,
    &MIDDLE_BODY,
    &LARGE_BODY,
    &SHIELDED_BODY,
    &STAR,
]);

const STAR_READY: Scenario = Scenario::new("A damaging card to throw")
    .at(5, P0, TurnStep::PrecombatMain)
    .hand(P0, &["Test Star"])
    .library(P0, &["Test Star"; 5])
    .library(P1, &["Test Star"; 5]);

/// The left creature is worth most, but protection from the source prevents the damage.
#[test]
fn a_throw_that_deals_damage_is_not_aimed_at_a_protected_creature() {
    let scenario = STAR_READY.battlefield(P1, &["Test Shielded", "Test Large", "Test Small"]);
    let (t, s, _) = start::<Small>(&STAR_CARDS, &scenario);
    for (name, mut agent) in agents(&t) {
        let (seat, (x, _)) = aimed(&t, &s, &mut *agent);
        assert_eq!(seat, P1, "{name}");
        assert!(x > between(3, 1, 2).0 - 1, "{name}: {x}");
    }
}

/// One creature that 3 damage kills lies alone at the left, two that only get tapped lie next
/// to it, and two that it kills lie side by side at the right.
#[test]
fn a_throw_that_deals_damage_is_aimed_at_the_pair_it_kills() {
    const MAT: &[&str] = &[
        "Test Middle",
        "Test Large",
        "Test Large",
        "Test Small",
        "Test Small",
    ];
    let scenario = STAR_READY.battlefield(P1, MAT);
    let (t, s, _) = start::<Small>(&STAR_CARDS, &scenario);
    for (name, mut agent) in agents(&t) {
        let aim = aimed(&t, &s, &mut *agent);
        assert_eq!(aim, (P1, between(5, 3, 4)), "{name}");
    }
}

/// The opponent has one land, and P0 has a board that would be worth far more to hit.
#[test]
fn a_throw_never_goes_onto_the_throwers_own_mat() {
    let own = orb()
        .battlefield(P0, &[ORB, names::PLAINS, ANGEL, ANGEL, ANGEL])
        .battlefield(P1, &[names::ISLAND]);
    let (t, s, _) = start::<Small>(&CARDS, &own);
    for (name, mut agent) in agents(&t) {
        assert_eq!(aimed(&t, &s, &mut *agent).0, P1, "{name}");
    }
    assert_eq!(aimed(&t, &s, &mut GreedyAgent::new(&t)).0, P1);
}

/// Of two opponents, the one whose permanents are worth more is thrown at, though the other
/// comes first in turn order.
#[test]
fn a_throw_goes_onto_the_mat_worth_most_of_several() {
    let three = orb()
        .seats(3)
        .battlefield(P1, &[names::ISLAND])
        .battlefield(P2, &[SMALL, ANGEL])
        .library(P2, LANDS);
    let (t, s, _) = start::<Large>(&CARDS, &three);
    for (name, mut agent) in agents(&t) {
        assert_eq!(aimed(&t, &s, &mut *agent).0, P2, "{name}");
    }
    assert_eq!(aimed(&t, &s, &mut GreedyAgent::new(&t)).0, P2);
}

/// P1's Angel deals the last damage next turn, and P0 has no other answer. If it dies, P1
/// draws from an empty library first.
const fn last_chance() -> Scenario {
    orb()
        .life(P0, 3)
        .battlefield(P1, &[ANGEL])
        .library(P1, &[names::ISLAND])
}

fn throws(d: &Decision, c: Choice) -> bool {
    d.candidates.option(c).is_some_and(uses)
}

/// Whether `agent` uses the Orb at the start of `scenario`.
fn at_once(scenario: &Scenario, agent: New<'_>) -> bool {
    let (t, s, d) = start::<Small>(&CARDS, scenario);
    let mut x = Scratch::new();
    let obs = observe(&s, &t, &mut x, d.decider);
    throws(&d, agent(&t).choose(obs, &d, AgentDecision(0)))
}

/// Whether `agent` uses the Orb by the end of P1's next turn, now or in response to
/// anything.
fn in_time(scenario: &Scenario, agent: New<'_>) -> bool {
    let (t, mut s, _) = start::<Small>(&CARDS, scenario);
    let mut agents = [agent(&t), Box::new(GreedyAgent::new(&t))];
    let mut asked = [AgentDecision(0); 2];
    while let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) {
        if s.turn().number() > 6 {
            break;
        }
        let i = d.decider.index();
        let mut x = Scratch::new();
        let c = agents[i].choose(observe(&s, &t, &mut x, d.decider), &d, asked[i].take());
        if d.decider == P0 && throws(&d, c) {
            return true;
        }
        apply(&mut s, &t, &mut x, &mut Replay, c);
    }
    false
}

#[test]
fn the_orb_is_used_on_the_permanent_that_would_win_the_game() {
    let scenario = last_chance();
    assert!(in_time(&scenario, &|t| Box::new(mcts(t, 3))));
    for family in [FIXED, RESAMPLED, TURN] {
        assert!(
            in_time(&scenario, &|t| Box::new(long(t, family, 3))),
            "{family}"
        );
    }
}

/// A rollout uses the card as it would a removal spell: only on a permanent worth one.
#[test]
fn a_rollout_uses_the_orb_only_on_a_permanent_worth_removal() {
    let greedy = |t: &GameTable| -> Box<dyn Agent> { Box::new(GreedyAgent::new(t)) };
    assert!(at_once(&last_chance(), &greedy));
    assert!(!at_once(&orb().battlefield(P1, &[names::ISLAND]), &greedy));
}

#[test]
fn the_same_seed_makes_the_same_move() {
    let scenario = last_chance();
    let (t, s, d) = start::<Small>(&CARDS, &scenario);
    for seed in 0..4 {
        let search = |mut agent: Box<dyn Agent>| -> (Choice, Search) {
            let mut x = Scratch::new();
            let c = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
            (c, agent.last_search().unwrap().clone())
        };
        assert_eq!(
            search(Box::new(mcts(&t, seed))),
            search(Box::new(mcts(&t, seed)))
        );
        for family in [FIXED, RESAMPLED] {
            assert_eq!(
                search(Box::new(long(&t, family, seed))),
                search(Box::new(long(&t, family, seed)))
            );
        }
    }
}

/// The questions of a throw below the Orb's activation each have the one answer that was
/// worked out, however often a tree comes to them.
#[test]
fn a_tree_has_one_child_for_each_question_of_a_throw() {
    let scenario = last_chance().battlefield(P1, &[ANGEL, SMALL, ANGEL]);
    let (t, s, d) = start::<Small>(&CARDS, &scenario);
    let activate = (0..d.len())
        .map(Choice::at)
        .find(|&c| throws(&d, c))
        .unwrap();
    let labels = |_: &GameTable, _: &State, d: &Decision| {
        (0..d.len())
            .map(|i| format!("{:?} {i}", d.prompt.purpose))
            .collect()
    };
    for family in [FIXED, RESAMPLED] {
        let mut x = Scratch::new();
        let obs = observe(&s, &t, &mut x, P0);
        let report = long(&t, family, 3).choose_with_tree(obs, &d, [activate, Choice(0)], labels);
        let mut asked = 0;
        for level in &report.branches[0].levels {
            for reached in &level.decisions {
                if matches!(
                    reached.kind,
                    DecisionKind::ChooseObject | DecisionKind::Mode
                ) {
                    asked += 1;
                    assert_eq!(
                        reached.children.len(),
                        1,
                        "{family}: {:?}",
                        reached.children
                    );
                    assert!(reached.children[0].1.count > 1);
                }
            }
        }
        assert_eq!(asked, 3, "{family}: a player, a card and an aim");
    }
}

/// P0 wins by attacking with the Oak next turn if the throw removes both of the opponent's
/// Angels, and loses to either one. A throw between the two hits both about half the time,
/// and a rollout's, at the center of one, far less often. The Oak grows as P0 draws. With 124
/// counters that takes its power past what `Small` holds, so every iteration in which the
/// throw hits both is played again, and would lose if it were not aimed as it was.
#[test]
fn an_iteration_played_again_in_large_repeats_its_throws() {
    const FITS: &[Permanent] = &[
        Permanent::new(ORB),
        Permanent::new(names::PLAINS),
        Permanent::new(names::BURLFIST_OAK).counters(CounterKind::PlusOne, 100),
    ];
    const OUTGROWS: &[Permanent] = &[
        Permanent::new(ORB),
        Permanent::new(names::PLAINS),
        Permanent::new(names::BURLFIST_OAK).counters(CounterKind::PlusOne, 124),
    ];
    let worth = |board, new: New<'_>| {
        let scenario = Scenario::new("The Oak outgrows Small after a throw")
            .at(5, P0, TurnStep::PostcombatMain)
            .life(P0, 3)
            .life(P1, 20)
            .permanents(P0, board)
            .library(P0, LANDS)
            .battlefield(P1, &[ANGEL, ANGEL])
            .library(P1, LANDS);
        let (t, s, d) = start::<Small>(&CARDS, &scenario);
        let mut agent = new(&t);
        let mut x = Scratch::new();
        agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
        let c = (0..d.len())
            .map(Choice::at)
            .find(|&c| throws(&d, c))
            .unwrap();
        agent.last_search().unwrap().means[usize::from(c.index())].unwrap()
    };
    let budget = Budget {
        iterations: 600,
        trees: 1,
        parallel: false,
    };
    let searches: [New<'_>; 2] = [
        &|t| Box::new(Mcts::new(t, Sight::Omniscient, budget, 3)),
        &|t| Box::new(long(t, "pimc1/omniscient/rollout/tuned", 3)),
    ];
    for new in searches {
        let (fits, outgrows) = (worth(FITS, new), worth(OUTGROWS, new));
        assert!((0.35..0.75).contains(&fits), "{fits}");
        assert!((fits - outgrows).abs() < 0.1, "{fits} {outgrows}");
    }
}
