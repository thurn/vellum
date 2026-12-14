//! The win prover (`vellum_search::prove`) on Doomsday positions: a pile cracked this turn, a
//! pile built now and cracked next turn, and a win that would need the order of a library the
//! player has not seen, which it must not prove; and the champion with the `prove` option
//! following a proven pile to its win, never proving the same planning point twice in a turn,
//! and never proving at all in a game with no way to win but damage while nobody's life is low.

use vellum_card_names::decks::{ELDRAZI_AGGRO, ELDRAZI_AGGRO_SIDEBOARD, LEGACY_DOOMSDAY};
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::ids::{CardId, CardIx};
use vellum_engine::{
    Choice, Counts, Decision, Format, GameTable, Number, Opt, Outcome, Profile, Replay, Scratch,
    Small, State, Step, apply, next, observe,
};
use vellum_scenario::{P0, P1, Scenario};
use vellum_search::prove::{LETHAL_WATCH, Proof, ProveSettings, Prover, find};
use vellum_search::{Agent, AgentDecision, DEEP_SEARCHER, Family, LongSearch, Options, Settings};

/// The rest of the Doomsday deck once `out` are taken from it.
fn rest_of_deck(out: &[&str]) -> &'static [&'static str] {
    let mut cards: Vec<&'static str> = LEGACY_DOOMSDAY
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
            find(&d, first).is_some(),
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
        // Twice what the prover spends.
        steps: 3_500,
        max_depth: 40,
    };
    let (proof, counts) = prove(&scenario, settings);
    let proof = proof.unwrap_or_else(|| panic!("no proof in {} steps", counts.decision_work()));
    assert!(!proof.pile.is_empty(), "the line builds a pile");
}

#[test]
fn prover_builds_a_pile_now_for_next_turn() {
    let scenario = doomsday(
        "Ritual into Doomsday with Brainstorm and a land in hand",
        &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
        &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
    );
    let settings = ProveSettings {
        turns: 2,
        // Twice what the prover spends.
        steps: 6_500,
        max_depth: 40,
    };
    let (proof, counts) = prove(&scenario, settings);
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

/// The champion with `prove`, from the position the prover builds a pile in for next turn,
/// against an opponent that passes: it proves the win at its first decision, then answers
/// every decision with more than one candidate from the plan (casting Doomsday, picking and
/// ordering the pile, and the next turn's plays), never searching, until it wins.
#[test]
fn the_champion_with_prove_follows_its_plan_to_the_win() {
    let scenario = doomsday(
        "Ritual into Doomsday with Brainstorm and a land in hand",
        &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
        &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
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
        // The prover gets an eighth, 250,000 steps: about four times what it spends in the
        // world this seed deals. How much it spends depends much on the deal, since it tries
        // the library's cards in slot order: other seeds' worlds took from 400,000 steps to
        // more than 40 million.
        work: 2_000_000,
        threads: 1,
        miniature: None,
    };
    let (t, mut s, mut d) = at_first_decision(&scenario);
    let first_turn = s.turn().number();
    let mut agent = LongSearch::new(&t, settings, 3);
    let mut x = Scratch::new();
    let mut at = AgentDecision(0);
    let mut planned = 0;
    for _ in 0..2_000 {
        let c = if d.decider == P0 {
            let c = agent.choose(observe(&s, &t, &mut x, P0), &d, at);
            at = at.next();
            if d.len() > 1 {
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
    assert!(!t.has_win_goal());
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
    assert!(t.has_win_goal());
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
