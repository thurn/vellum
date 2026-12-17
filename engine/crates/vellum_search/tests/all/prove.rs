//! The win prover (`vellum_search::prove`) on Doomsday positions: a pile cracked this turn, a
//! pile built now and cracked next turn, and a win that would need the order of a library the
//! player has not seen, which it must not prove; and the champion with the `prove` option
//! following a proven pile to its win, never proving the same planning point twice in a turn,
//! never proving at all in a game with no way to win but damage while nobody's life is low, and
//! countering an opponent's Doomsday that the threat check proves wins.

use vellum_card_names::decks::{
    ELDRAZI_AGGRO, ELDRAZI_AGGRO_SIDEBOARD, LEGACY_DOOMSDAY, LEGACY_JESKAI_CONTROL,
};
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::event::Sink;
use vellum_engine::ids::{CardId, CardIx};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, Format, GameTable, Number, Opt, Outcome, Profile,
    Replay, Scratch, Slot, Small, State, Step, TurnStep, Zone, ZoneKey, apply, next, observe,
};
use vellum_scenario::{Action, Live, P0, P1, Scenario};
use vellum_search::prove::{LETHAL_WATCH, Proof, ProveSettings, Prover, find};
use vellum_search::{Agent, AgentDecision, DEEP_SEARCHER, Family, LongSearch, Options, Settings};

/// The rest of the Doomsday deck once `out` are taken from it.
fn rest_of_deck(out: &[&str]) -> &'static [&'static str] {
    rest_of(LEGACY_DOOMSDAY, out)
}

/// The rest of `deck` once `out` are taken from it.
fn rest_of(deck: &[(u8, &'static str)], out: &[&str]) -> &'static [&'static str] {
    let mut cards: Vec<&'static str> = deck
        .iter()
        .flat_map(|&(n, card)| std::iter::repeat_n(card, usize::from(n)))
        .collect();
    for card in out {
        let i = cards.iter().position(|c| c == card).expect("in the deck");
        cards.remove(i);
    }
    Box::leak(cards.into_boxed_slice())
}

/// The game of `scenario` at its first decision, which is seat 0's.
fn at_first_decision(scenario: &Scenario) -> (GameTable, State, Decision) {
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(d.decider, P0);
    (t, s, d)
}

/// A Doomsday position: seat 0 with `battlefield` and `hand` and the rest of the deck as
/// their library, seat 1 with two Islands.
fn doomsday(
    title: &'static str,
    battlefield: &'static [&'static str],
    hand: &'static [&'static str],
) -> Scenario {
    let mut out = battlefield.to_vec();
    out.extend_from_slice(hand);
    Scenario::new(title)
        .battlefield(P0, battlefield)
        .hand(P0, hand)
        .library(P0, rest_of_deck(&out))
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// The prover's answer from the scenario's first decision, and the work it counted.
fn prove(
    scenario: &Scenario,
    settings: ProveSettings,
) -> (Option<Proof<vellum_engine::Small>>, Counts) {
    let (t, s, d) = at_first_decision(scenario);
    let mut x = Scratch::new();
    let proof = Prover::new(&t, P0, settings).prove(&s, &d, &mut x);
    if let Some(proof) = &proof {
        let first = proof.line.first().expect("a line from the decision asked");
        assert!(
            find(&d, &first.answer).is_some(),
            "the first answer is among the candidates"
        );
    }
    (proof, x.counts)
}

#[test]
fn prover_cracks_a_pile_this_turn() {
    let scenario = doomsday(
        "Ritual, Doomsday, Oracle and two Street Wraith",
        &[UNDERGROUND_SEA, ISLAND, SWAMP, UNDERGROUND_SEA],
        &[
            DARK_RITUAL,
            DOOMSDAY,
            THASSAS_ORACLE,
            STREET_WRAITH,
            STREET_WRAITH,
        ],
    );
    let settings = ProveSettings {
        turns: 0,
        // About twice the 783 steps the proof takes.
        steps: 1_600,
        max_depth: 40,
    };
    let (proof, counts) = prove(&scenario, settings);
    let proof = proof.unwrap_or_else(|| panic!("no proof in {} steps", counts.decision_work()));
    assert!(!proof.pile.is_empty(), "the line builds a pile");
}

fn next_turn_pile() -> Scenario {
    doomsday(
        "Ritual into Doomsday with Brainstorm and a land in hand",
        &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
        &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
    )
}

// The first proof takes 467 steps across the deals below. Allow about twice that.
const NEXT_TURN: ProveSettings = ProveSettings {
    turns: 2,
    steps: 1_000,
    max_depth: 40,
};

#[test]
fn prover_builds_the_same_pile_across_deals() {
    let (t, s, d) = at_first_decision(&next_turn_pile());
    let mut x = Scratch::new();
    let obs = observe(&s, &t, &mut x, P0);
    let mut prover = Prover::new(&t, P0, NEXT_TURN);
    let mut first = None;
    println!("seed     steps    pile");
    for seed in 0..16 {
        let world = obs.determinize(&t, &mut SplitMix64::new(seed));
        let mut scratch = Scratch::new();
        let proof = prover.prove(&world, &d, &mut scratch);
        let steps = scratch.counts.decision_work();
        let proof = proof.unwrap_or_else(|| panic!("seed {seed}: no proof in {steps} steps"));
        let pile: Vec<_> = proof
            .pile
            .iter()
            .map(|&slot| world.definition_name(&t, slot))
            .collect();
        println!("{seed:>4} {steps:>9}    {pile:?}");
        assert!(!pile.is_empty());
        if let Some(expected) = &first {
            assert_eq!(&(pile, steps), expected, "seed {seed}");
        } else {
            first = Some((pile, steps));
        }
    }
}

#[test]
fn prover_builds_a_pile_now_for_next_turn() {
    let (proof, counts) = prove(&next_turn_pile(), NEXT_TURN);
    let proof = proof.unwrap_or_else(|| panic!("no proof in {} steps", counts.decision_work()));
    assert!(!proof.pile.is_empty(), "the line builds a pile");
}

/// Brainstorm draws three cards, and Street Wraith cycles for one more, so Thassa's Oracle
/// with a devotion of two wins over a library of up to four cards. Over three cards the line
/// sees the whole library, which the decklist already says; over four it sees the top three,
/// and a win from that depends on their order, which the player does not know.
#[test]
fn prover_never_proves_from_the_order_of_an_unknown_library() {
    let position = |library: &'static [&'static str]| {
        Scenario::new("Brainstorm into Oracle")
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P0, &[BRAINSTORM, SWAMP, SWAMP])
            .library(P0, library)
            .battlefield(P1, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND; 20])
    };
    let settings = ProveSettings {
        turns: 0,
        steps: 2_000,
        max_depth: 20,
    };
    let (whole, _) = prove(
        &position(&[THASSAS_ORACLE, STREET_WRAITH, ISLAND]),
        settings,
    );
    assert!(whole.is_some(), "seeing the whole library proves the win");
    let (part, _) = prove(
        &position(&[THASSAS_ORACLE, STREET_WRAITH, ISLAND, ISLAND]),
        settings,
    );
    assert!(part.is_none(), "{part:?}");
}

/// A pass, a no, a finish or a keep where `d` offers one, else its first candidate.
fn passive(d: &Decision) -> Choice {
    (0..d.len())
        .map(|i| Choice(u16::try_from(i).unwrap()))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Pass | Opt::No | Opt::Done | Opt::Keep)
            )
        })
        .unwrap_or(Choice(0))
}

/// Stock Up offers two picks of Thassa's Oracle because the opponent has seen one
/// copy. Either pick leads to the same win against a player who passes.
#[test]
fn the_prover_tries_one_copy_when_choosing_from_a_look() {
    let scenario = Scenario::new("Stock Up finds three copies of Thassa's Oracle")
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[STOCK_UP])
        .library(P0, &[THASSAS_ORACLE; 3])
        .library(P1, &[ISLAND; 10]);
    let (t, mut s, d) = at_first_decision(&scenario);
    let top = *s.library(P0).last().unwrap();
    s.reveal(&mut Sink::off(), P0, top);
    let cast = (0..d.len())
        .map(|i| Choice(u16::try_from(i).unwrap()))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })))
        .expect("Stock Up is castable");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, cast);
    let pick = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before Stock Up resolved");
        };
        if d.kind == DecisionKind::ChooseObject {
            break d;
        }
        apply(&mut s, &t, &mut x, &mut Replay, passive(&d));
    };
    assert_eq!(pick.len(), 2);
    let settings = ProveSettings {
        turns: 0,
        steps: 10_000,
        max_depth: 10,
    };
    let mut prover = Prover::new(&t, P0, settings);
    let proofs = prover.prove_several(&s, &pick, 2, &mut x);
    assert!(prover.exhausted());
    assert_eq!(proofs.len(), 1);
    assert_eq!(find(&pick, &proofs[0].line[0].answer), Some(Choice(0)));
}

/// A decision's work for the champion with `prove` at the planning point of
/// [`next_turn_pile`]: the prover gets a sixteenth, and the plan check about as much, enough to
/// replay its plans and each response in more than the eight worlds it needs.
const PLAN_WORK: u64 = 200_000;

/// The position of [`next_turn_pile`] with seat 1 holding `hand`, shown to seat 0, so that
/// every world dealt from seat 0's observation holds it.
fn next_turn_pile_against(hand: &'static [&'static str]) -> (GameTable, State, Decision) {
    let (t, mut s, d) = at_first_decision(&next_turn_pile().hand(P1, hand));
    let held = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| held.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    (t, s, d)
}

/// Whether the champion with `prove` and `work` steps adopts a plan at `d`, and the prover's
/// own answer there with a sixteenth of `work`, the share the agent gives it.
fn adopts(t: &GameTable, s: &State, d: &Decision, work: u64) -> (bool, Option<Proof<Small>>) {
    let mut agent = LongSearch::new(t, proving_champion(work), 3);
    let mut x = Scratch::new();
    agent.choose(observe(s, t, &mut x, P0), d, AgentDecision(0));
    let settings = ProveSettings {
        steps: work / 16,
        ..NEXT_TURN
    };
    let proof = Prover::new(t, P0, settings).prove(s, d, &mut Scratch::new());
    (agent.follows_plan(), proof)
}

/// The prover answers the opponent with passes, so it proves the next-turn pile whatever the
/// opponent holds. With Force of Will, a blue card to exile for it and two untapped Islands in
/// every dealt world, the plan check finds the plan countered and the agent plays the search's
/// answer instead.
#[test]
fn the_champion_with_prove_drops_a_plan_force_of_will_stops() {
    let (t, s, d) = next_turn_pile_against(&[FORCE_OF_WILL, BRAINSTORM]);
    let (adopted, proof) = adopts(&t, &s, &d, PLAN_WORK);
    assert!(proof.is_some(), "the prover proves the pile");
    assert!(!adopted, "adopted a plan Force of Will counters");
}

/// With a budget whose plan check cannot replay its plans in eight worlds, the agent plays the
/// search's answer, though the prover finds the same plans.
#[test]
fn the_champion_with_prove_adopts_no_plan_on_too_few_worlds() {
    let (t, s, d) = next_turn_pile_against(&[ISLAND, ISLAND]);
    // The prover gets 550 steps, enough for the proof's 467, and spends them all looking for
    // more plans. The check gets the 550 left of the eighth, about six worlds at the 90 steps
    // a world's replays take here.
    let (adopted, proof) = adopts(&t, &s, &d, 8_800);
    assert!(proof.is_some(), "the prover proves the pile");
    assert!(
        !adopted,
        "adopted a plan the check did not replay in enough worlds"
    );
}

/// The champion with `prove`, from the position the prover builds a pile in for next turn,
/// against an opponent holding only lands and passing: it proves the win at its first
/// decision, where it also searches for its own answer, and the plan check adopts the plan.
/// It then answers every later decision with more than one candidate from the plan (picking
/// and ordering the pile, and the next turn's plays), never searching, until it wins.
#[test]
fn the_champion_with_prove_follows_its_plan_to_the_win() {
    let (t, mut s, mut d) = next_turn_pile_against(&[ISLAND, ISLAND]);
    let first_turn = s.turn().number();
    let mut agent = LongSearch::new(&t, proving_champion(PLAN_WORK), 3);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    let mut planned = 0;
    for _ in 0..2_000 {
        let c = if d.decider == P0 {
            // The planning point, where the agent also searches for its own answer.
            let plans_here = at == AgentDecision(0);
            let c = agent.choose(observe(&s, &t, &mut x, P0), &d, at);
            if plans_here {
                assert!(agent.follows_plan(), "the plan check adopts no plan");
            }
            at = at.next();
            if d.len() > 1 && !plans_here {
                assert!(
                    agent.last_search().is_none(),
                    "searched at {:?} after {planned} answers from the plan",
                    d.kind
                );
                planned += 1;
            }
            c
        } else {
            passive(&d)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(n) => d = n,
            Step::Over(outcome) => {
                assert_eq!(outcome, Outcome::Win(P0));
                assert!(s.turn().number() > first_turn, "the win comes next turn");
                return;
            }
        }
    }
    panic!("no end to the game");
}

/// The champion with `prove` from a position whose Doomsday needs the black mana of an
/// Underground Sea that Polluted Delta fetches, so the proven line shuffles the library before
/// it picks the pile. A shuffle deals the library's cards anew among its slots, so after it a
/// slot of the proving world holds another card than it did when the agent planned, and the
/// real game's shuffle deals the cards differently again. The plan picks the pile by the cards
/// the line picked, and answers every later decision from the plan until it wins.
#[test]
fn the_champion_with_prove_follows_its_plan_past_a_shuffle() {
    follows_its_plan_to_the_win(&fetch_for_doomsday(&[]));
}

/// The same with a Street Wraith in the graveyard, which the agent knows, besides those in the
/// library, which it does not. A pile of Street Wraiths picked by card from the library must
/// not take the one in the graveyard, which the line picks by its own slot.
#[test]
fn the_champion_with_prove_picks_by_card_around_a_known_copy() {
    follows_its_plan_to_the_win(&fetch_for_doomsday(&[STREET_WRAITH]));
}

/// Doomsday with Polluted Delta to crack for its third black mana and Brainstorm for next turn,
/// with `graveyard` in seat 0's graveyard.
fn fetch_for_doomsday(graveyard: &'static [&'static str]) -> Scenario {
    let battlefield = &[POLLUTED_DELTA, UNDERGROUND_SEA, UNDERGROUND_SEA];
    let hand = &[DOOMSDAY, BRAINSTORM];
    let mut out = battlefield.to_vec();
    out.extend_from_slice(hand);
    out.extend_from_slice(graveyard);
    Scenario::new("Fetch a third black source for Doomsday, Brainstorm next turn")
        .battlefield(P0, battlefield)
        .hand(P0, hand)
        .graveyard(P0, graveyard)
        .library(P0, rest_of_deck(&out))
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20])
}

/// Plays `scenario` with the champion with `prove` in seat 0 against an opponent that passes,
/// and checks that it proves a win at its first decision and then answers every decision with
/// more than one candidate from its plan, never searching, until it wins.
fn follows_its_plan_to_the_win(scenario: &Scenario) {
    // The proof takes up to 60,000 steps, by the deal, and the prover gets a sixteenth of the
    // decision's work.
    let settings = proving_champion(16 * 80_000);
    let (t, mut s, mut d) = at_first_decision(scenario);
    let mut agent = LongSearch::new(&t, settings, 3);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    let mut planned = 0;
    for _ in 0..2_000 {
        let c = if d.decider == P0 {
            let plans_here = at == AgentDecision(0);
            let c = agent.choose(observe(&s, &t, &mut x, P0), &d, at);
            at = at.next();
            if d.len() > 1 && !plans_here {
                assert!(
                    agent.last_search().is_none(),
                    "searched at {:?} after {planned} answers from the plan",
                    d.kind
                );
                planned += 1;
            }
            c
        } else {
            passive(&d)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(n) => d = n,
            Step::Over(outcome) => {
                assert_eq!(outcome, Outcome::Win(P0));
                return;
            }
        }
    }
    panic!("no end to the game");
}

/// The champion with `prove` follows its plan from the position above until the opponent
/// counters Doomsday. The plan passed with Doomsday on the stack, assuming the opponent would
/// pass too, so with Counterspell on top of it the agent drops the plan and searches.
#[test]
fn the_champion_with_prove_drops_its_plan_when_the_opponent_responds() {
    let scenario = doomsday(
        "Ritual into Doomsday with Brainstorm, against Counterspell",
        &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
        &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
    )
    .hand(P1, &[COUNTERSPELL]);
    let (t, mut s, mut d) = at_first_decision(&scenario);
    let mut agent = LongSearch::new(&t, proving_champion(PLAN_WORK), 3);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    let mut countered = false;
    let doomsday_cast = |s: &State| {
        Slot::all().any(|slot| {
            s.object(slot).zone() == Zone::Stack && s.definition_name(&t, slot) == DOOMSDAY
        })
    };
    for _ in 0..500 {
        let c = if d.decider == P0 {
            let c = agent.choose(observe(&s, &t, &mut x, P0), &d, at);
            if d.len() > 1 && at != AgentDecision(0) {
                if countered {
                    assert!(
                        agent.last_search().is_some(),
                        "followed the plan past Counterspell"
                    );
                    return;
                }
                assert!(
                    agent.last_search().is_none(),
                    "searched before Counterspell"
                );
            }
            at = at.next();
            c
        } else if !countered && d.kind == DecisionKind::Priority && doomsday_cast(&s) {
            countered = true;
            (0..d.len())
                .map(|i| Choice(u16::try_from(i).unwrap()))
                .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })))
                .expect("Counterspell is castable")
        } else if d.kind == DecisionKind::Priority {
            passive(&d)
        } else {
            Choice(0)
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
        let Step::Decide(n) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before the agent answered Counterspell");
        };
        d = n;
    }
    panic!("the opponent never countered Doomsday");
}

/// The champion with `prove` and `work` steps a decision.
fn proving_champion(work: u64) -> Settings {
    Settings {
        family: Family {
            options: Options {
                prove: true,
                ..DEEP_SEARCHER.options
            },
            ..DEEP_SEARCHER
        },
        work,
        threads: 1,
        miniature: None,
    }
}

/// Brainstorm into Thassa's Oracle over a library of four cards proves no win, since it would
/// depend on the library's order. Asked again at the same planning point, with nothing of its
/// own changed, the agent remembers the failure and spends no steps on it.
#[test]
fn the_champion_proves_a_failed_planning_point_once_a_turn() {
    let scenario = Scenario::new("Brainstorm into Oracle over four cards")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[BRAINSTORM, SWAMP, SWAMP])
        .library(P0, &[THASSAS_ORACLE, STREET_WRAITH, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, s, d) = at_first_decision(&scenario);
    let mut agent = LongSearch::new(&t, proving_champion(40_000), 0);
    let mut x = Scratch::new();
    agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
    let first = agent.prover_steps();
    assert!(first > 0, "the first ask runs the prover");
    agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(1));
    assert_eq!(agent.prover_steps(), first, "the second ask proves nothing");
}

/// Two Eldrazi aggro decks win only by damage, so their table has no win goal and its games
/// never run the prover above `LETHAL_WATCH` life.
#[test]
fn a_table_that_wins_only_by_damage_has_no_win_goal() {
    let t = GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [ELDRAZI_AGGRO, ELDRAZI_AGGRO],
        [ELDRAZI_AGGRO_SIDEBOARD, ELDRAZI_AGGRO_SIDEBOARD],
    )
    .unwrap();
    assert!(!t.has_win_goal(P0) && !t.has_win_goal(P1));
}

/// Thassa's Oracle wins on devotion against the library's size, so the Doomsday table has a
/// win goal, and a card ranks by how many of the quantities it reads, and mana, the card
/// changes: Thassa's Oracle adds to devotion and looks at the library, a land only makes mana,
/// and Force of Will changes neither.
#[test]
fn a_table_with_a_win_ranks_cards_by_what_they_change() {
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [LEGACY_DOOMSDAY, LEGACY_DOOMSDAY],
    )
    .unwrap();
    assert!(t.has_win_goal(P0));
    let relevance = |card: &str| {
        let i = (0..t.len())
            .map(CardIx::from_index)
            .find(|&i| t.def(i).name == card)
            .expect("in the table");
        t.relevance(i)
    };
    assert_eq!(
        [THASSAS_ORACLE, ISLAND, FORCE_OF_WILL].map(relevance),
        [2, 1, 0]
    );
}

/// Between two Eldrazi aggro decks, which win only by damage, the champion with `prove` never
/// runs the prover while both players' life is above `LETHAL_WATCH`.
#[test]
fn a_game_with_no_win_goal_runs_no_prover_at_high_life() {
    let t = GameTable::with_sideboards(
        Format::CONSTRUCTED,
        &CARDS,
        [ELDRAZI_AGGRO, ELDRAZI_AGGRO],
        [ELDRAZI_AGGRO_SIDEBOARD, ELDRAZI_AGGRO_SIDEBOARD],
    )
    .unwrap();
    let mut s: State<Small> = State::new(&t, 5, Profile::SMART).unwrap();
    let mut agents = [0, 1].map(|seed| LongSearch::new(&t, proving_champion(4_000), seed));
    let mut asked = [AgentDecision(0); 2];
    let mut x = Scratch::new();
    let low = |s: &State| {
        [P0, P1]
            .iter()
            .any(|&p| s.player(p).life().to_i64() <= LETHAL_WATCH)
    };
    let mut decisions = 0;
    while !low(&s) && decisions < 400 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            break;
        };
        let i = d.decider.index();
        let c = agents[i].choose(observe(&s, &t, &mut x, d.decider), &d, asked[i].take());
        apply(&mut s, &t, &mut x, &mut Replay, c);
        decisions += 1;
    }
    assert!(s.turn().number() > 4, "the game reaches its main phases");
    assert_eq!(agents.map(|a| a.prover_steps()), [0, 0]);
}

/// Only seat 1's deck holds a win other than damage (Thassa's Oracle in its library), so seat
/// 0, with Brainstorm and lands, has no planning point at its main phase while seat 1's life
/// is above `LETHAL_WATCH`.
#[test]
fn a_player_with_no_win_goal_runs_no_prover_at_high_life() {
    let scenario = Scenario::new("Brainstorm against a deck with Thassa's Oracle")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[BRAINSTORM, SWAMP])
        .library(P0, &[ISLAND; 20])
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[THASSAS_ORACLE, ISLAND, ISLAND]);
    let (t, s, d) = at_first_decision(&scenario);
    assert!(!t.has_win_goal(P0) && t.has_win_goal(P1));
    assert_eq!(s.turn().step(), TurnStep::PrecombatMain);
    let mut agent = LongSearch::new(&t, proving_champion(40_000), 0);
    agent.choose(
        observe(&s, &t, &mut Scratch::new(), P0),
        &d,
        AgentDecision(0),
    );
    assert_eq!(agent.prover_steps(), 0);
}

/// Seat 0 casts Doomsday with a Street Wraith in hand, against an opponent showing Thoughtseize
/// with the mana to cast it. Its first decision, after the scenario has revealed the opponent's
/// hand.
fn against_thoughtseize() -> (GameTable, State, Decision) {
    let scenario = Scenario::new("Doomsday with a Street Wraith against Thoughtseize")
        .battlefield(P0, &[SWAMP, UNDERGROUND_SEA, UNDERGROUND_SEA, ISLAND])
        .hand(P0, &[DOOMSDAY, STREET_WRAITH])
        .library(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                STREET_WRAITH,
                ISLAND,
                THASSAS_ORACLE,
                STREET_WRAITH,
                ISLAND,
            ],
        )
        .battlefield(P1, &[SWAMP, ISLAND])
        .hand(P1, &[THOUGHTSEIZE])
        .library(P1, &[ISLAND; 20]);
    let (t, mut s, d) = at_first_decision(&scenario);
    let hand = s.zone(ZoneKey::Of(P1, Zone::Hand));
    for slot in Slot::all().filter(|&slot| hand.contains(slot)) {
        s.reveal(&mut Sink::off(), P1, slot);
    }
    (t, s, d)
}

/// Where Thassa's Oracle is when the opponent first decides on their own turn, and how many
/// cards seat 0's library then holds, after `p0` answers seat 0's decisions with more than one
/// candidate and the opponent passes.
fn oracle_at_their_turn(
    t: &GameTable,
    mut s: State,
    mut d: Decision,
    mut p0: impl FnMut(&State, &Decision) -> Choice,
) -> (Zone, usize) {
    let mut x = Scratch::new();
    for _ in 0..500 {
        if d.decider == P1 && s.turn().active() == P1 {
            let oracle = Slot::all()
                .find(|&slot| {
                    s.controller(slot) == P0 && s.definition_name(t, slot) == THASSAS_ORACLE
                })
                .expect("seat 0 owns Thassa's Oracle");
            let library = s.zone(ZoneKey::Of(P0, Zone::Library)).count();
            return (s.object(oracle).zone(), library as usize);
        }
        let c = if d.decider != P0 {
            passive(&d)
        } else if d.len() > 1 {
            p0(&s, &d)
        } else {
            Choice(0)
        };
        apply(&mut s, t, &mut x, &mut Replay, c);
        let Step::Decide(n) = next(&mut s, t, &mut x, &mut Replay) else {
            panic!("the game ended before the opponent's turn");
        };
        d = n;
    }
    panic!("the opponent's turn never came");
}

/// The prover answers the opponent with passes, so its proofs do not see Thoughtseize. Its
/// first proof here draws Thassa's Oracle this turn by cycling Street Wraith, leaving it in hand
/// for the opponent's Thoughtseize, and another keeps it in the library until the turn it
/// wins. The champion with `prove` plays its plans and its own answer against the opponent's
/// rollout policy and follows a plan that keeps Thassa's Oracle in the library.
#[test]
fn the_champion_with_prove_keeps_its_key_card_from_discard() {
    let (t, s, d) = against_thoughtseize();
    let settings = ProveSettings {
        turns: 2,
        steps: 1_000_000,
        max_depth: 40,
    };
    let proofs = Prover::new(&t, P0, settings).prove_several(&s, &d, 4, &mut Scratch::new());
    let exposed = |proof: &Proof<vellum_engine::Small>| {
        let mut line = proof.line.clone().into_iter();
        let (zone, _) = oracle_at_their_turn(&t, s, d, |_, d| {
            let planned = line.next().expect("a decision on the line");
            find(d, &planned.answer).expect("the line's answer")
        });
        zone == Zone::Hand
    };
    assert!(
        proofs.first().is_some_and(exposed),
        "the first proof draws Thassa's Oracle this turn"
    );
    assert!(
        proofs.iter().any(|p| !exposed(p)),
        "another proof keeps it in the library"
    );
    let family = Family {
        options: Options {
            prove: true,
            ..DEEP_SEARCHER.options
        },
        ..DEEP_SEARCHER
    };
    let settings = Settings {
        family,
        // The prover may spend 500,000 steps and finds four plans in under 100,000; the paired
        // games get the rest of the eighth, far more than their 80 short games spend.
        work: 8_000_000,
        threads: 1,
        miniature: None,
    };
    let mut agent = LongSearch::new(&t, settings, 3);
    let mut at = AgentDecision(0);
    let mut x = Scratch::new();
    let (zone, library) = oracle_at_their_turn(&t, s, d, |s, d| {
        let c = agent.choose(observe(s, &t, &mut x, P0), d, at);
        at = at.next();
        c
    });
    assert!(
        library <= 5,
        "Doomsday resolved: {library} cards in the library"
    );
    assert_eq!(zone, Zone::Library);
}

/// Legacy Jeskai Control (seat 0) holds Force of Will and Brainstorm over two Islands. On their
/// turn, the Doomsday deck (seat 1) casts Dark Ritual, then Doomsday with nothing else in hand.
/// Doomsday puts five cards of their choice on top of their library, and two Street Wraiths
/// over Thassa's Oracle win next turn: draw a Wraith, cycle both, and cast Oracle with two
/// cards left. Every world dealt from seat 0's observation holds those cards in that library.
///
/// With `prove`, the threat check proves that win for seat 1 and finds that Force of Will
/// stops it, so the agent counters Doomsday. Without `prove`, the test prints what it does.
#[test]
fn the_champion_with_prove_counters_a_proven_doomsday() {
    let doomsday = [
        UNDERGROUND_SEA,
        UNDERGROUND_SEA,
        SWAMP,
        DARK_RITUAL,
        DOOMSDAY,
    ];
    let jeskai = [ISLAND, ISLAND, FORCE_OF_WILL, BRAINSTORM];
    let scenario = Scenario::new("Doomsday into a held Force of Will")
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP])
        .hand(P1, &[DARK_RITUAL, DOOMSDAY])
        .library(P1, rest_of(LEGACY_DOOMSDAY, &doomsday))
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[FORCE_OF_WILL, BRAINSTORM])
        .library(P0, rest_of(LEGACY_JESKAI_CONTROL, &jeskai));
    for prove in [true, false] {
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        live.act(Action::cast(P1, DARK_RITUAL)).unwrap();
        live.act(Action::pass(P0)).unwrap();
        live.act(Action::cast(P1, DOOMSDAY)).unwrap();
        let Step::Decide(d) = live.position(Action::pass(P0)).unwrap() else {
            panic!("the game ended");
        };
        assert_eq!((d.decider, d.kind), (P0, DecisionKind::Priority));
        let t = live.table().clone();
        let mut s = *live.state();
        let family = Family {
            options: Options {
                prove,
                ..DEEP_SEARCHER.options
            },
            ..DEEP_SEARCHER
        };
        let settings = Settings {
            family,
            // At the ladder budget the threat check has 93,750 steps for four
            // worlds and the same amount to find a response.
            work: 3_000_000,
            threads: 1,
            miniature: None,
        };
        let mut agent = LongSearch::new(&t, settings, 1);
        let mut x = Scratch::new();
        let c = agent.choose(observe(&s, &t, &mut x, P0), &d, AgentDecision(0));
        let answer = live.name_of(&d, c);
        if !prove {
            eprintln!("without prove, the agent answers Doomsday with {answer:?}");
            continue;
        }
        assert_eq!(answer, Some(FORCE_OF_WILL), "{:?}", d.candidates.option(c));
        // Play on until the stack is empty: Force of Will's target and cost are the agent's.
        let mut at = AgentDecision(1);
        let mut c = c;
        for _ in 0..200 {
            apply(&mut s, &t, &mut x, &mut Replay, c);
            let Step::Decide(n) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            if s.stack().is_empty() {
                break;
            }
            c = if n.decider == P0 {
                let c = agent.choose(observe(&s, &t, &mut x, P0), &n, at);
                at = at.next();
                c
            } else {
                passive(&n)
            };
        }
        assert!(s.stack().is_empty(), "the stack resolves");
        let library = s.zone(ZoneKey::Of(P1, Zone::Library)).count();
        assert!(library > 5, "Doomsday resolved: {library} cards left");
        let countered =
            (s.zone(ZoneKey::Of(P1, Zone::Graveyard))).any(|slot| live.name(slot) == DOOMSDAY);
        assert!(countered, "Doomsday is in its owner's graveyard");
    }
}
