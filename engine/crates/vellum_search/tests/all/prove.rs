//! The win prover (`vellum_search::prove`) on Doomsday positions: a pile cracked this turn, a
//! pile built now and cracked next turn, and a win that would need the order of a library the
//! player has not seen, which it must not prove; and the champion with the `prove` option
//! following a proven pile to its win.

use vellum_card_names::decks::{
    ELDRAZI_AGGRO, ELDRAZI_AGGRO_SIDEBOARD, LEGACY_DOOMSDAY, LEGACY_JESKAI_CONTROL,
};
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::ids::{CardId, CardIx};
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, Format, GameTable, Opt, Outcome, Replay, Scratch,
    State, Step, TurnStep, Zone, ZoneKey, apply, next, observe,
};
use vellum_scenario::{Action, Live, P0, P1, Scenario};
use vellum_search::prove::{Proof, ProveSettings, Prover, find};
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
            // The threat check gets a sixteenth, 1.5 million steps, half for its four worlds.
            // The worlds this seed deals cost from 13,000 to 7.8 million steps to prove the
            // win in, and the second cheapest about 306,000, which the share left by the
            // worlds before it covers.
            work: 24_000_000,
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
