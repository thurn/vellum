//! The win prover (`vellum_search::prove`) on positions from the test decks: twelve where a win
//! exists and six where none does. Each win position is first played by hand in a `Scenario`
//! (its `line`), so a prover that misses it has missed a real win. Each position has its own step
//! budget, and the suite prints a table of the steps the prover spent.
//!
//! The Doomsday positions have no hand-played line here: a pile's contents are the prover's to
//! find, and `doomsday.rs` plays the same mechanism by hand. The Acererak loop positions are
//! hand-played up to the free cast that starts the loop (`omni_aluren.rs` plays the loop itself).

use vellum_card_names::decks::LEGACY_DOOMSDAY;
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::{Scratch, State, Step, TurnStep, next};
use vellum_scenario::prelude::*;
use vellum_search::prove::{ProveSettings, Prover};

/// How a position is meant to come out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    Win,
    NoWin,
}

struct Position {
    name: &'static str,
    /// The starting position, with no actions.
    setup: Scenario,
    /// A hand-played line from `setup` to a win, where one is written (see the module docs).
    line: Option<&'static [Action]>,
    settings: ProveSettings,
    want: Want,
}

const fn settings(turns: u16, steps: u64, max_depth: u16) -> ProveSettings {
    ProveSettings {
        turns,
        steps,
        max_depth,
    }
}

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

/// A Doomsday position: seat 0 with `battlefield` and `hand` and the rest of the deck as their
/// library, seat 1 with two Islands.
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

const DEEP: [&str; 30] = [ISLAND; 30];

const C1_LINE: &[Action] = &[
    ME.casts(SWORDS_TO_PLOWSHARES),
    ME.targets(GUIDE_OF_SOULS),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(THOUGHT_KNOT_SEER),
    wins(ME),
];

const C2_LINE: &[Action] = &[
    ME.casts(SWORDS_TO_PLOWSHARES),
    ME.targets(GUIDE_OF_SOULS),
    Resolve,
    ME.casts(FATAL_PUSH),
    ME.targets(OCELOT_PRIDE),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(THOUGHT_KNOT_SEER),
    ME.attacks_with(REALITY_SMASHER),
    wins(ME),
];

const ORACLE_LINE: &[Action] = &[ME.casts(THASSAS_ORACLE), Resolve, Resolve, wins(ME)];

const BOWMASTERS_LINE: &[Action] = &[
    ME.casts(ORCISH_BOWMASTERS),
    Resolve,
    ME.targets_player(THEM),
    Resolve,
    wins(ME),
];

const JACE_LINE: &[Action] = &[
    ME.casts(JACE_WIELDER_OF_MYSTERIES),
    Resolve,
    ME.activates(JACE_WIELDER_OF_MYSTERIES, 1),
    ME.targets_player(ME),
    Resolve,
    wins(ME),
];

const ORDER_LINE: &[Action] = &[
    ME.casts(NATURAL_ORDER),
    Resolve,
    ME.picks_up_to(CRATERHOOF_BEHEMOTH),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CRATERHOOF_BEHEMOTH),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    wins(ME),
];

const ZENITH_LINE: &[Action] = &[
    ME.casts(GREEN_SUNS_ZENITH),
    ME.x(8),
    Resolve,
    ME.picks_up_to(CRATERHOOF_BEHEMOTH),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CRATERHOOF_BEHEMOTH),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    ME.attacks_with(FORMIDABLE_SPEAKER),
    wins(ME),
];

const fn free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: vellum_engine::card::FaceIx::FRONT,
        costs: vellum_engine::card::Castings::FREE,
    }
}

/// Show and Tell puts in Omniscience, which makes Acererak free: the first free cast is the
/// start of the loop `omni_aluren.rs` plays out.
const SHOW_LINE: &[Action] = &[
    ME.casts(SHOW_AND_TELL),
    ME.picks_up_to(OMNISCIENCE),
    ME.controls(OMNISCIENCE, 1),
    free(ACERERAK_THE_ARCHLICH),
    Resolve,
    Resolve,
];

const OMNI_LINE: &[Action] = &[free(ACERERAK_THE_ARCHLICH), Resolve, Resolve];

/// Four Forests and four creatures with no abilities, so the Forests pay for the spell and the
/// creatures are free to attack.
const HOOF_MANA: [&str; 8] = [
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FORMIDABLE_SPEAKER,
    FORMIDABLE_SPEAKER,
    FORMIDABLE_SPEAKER,
    FORMIDABLE_SPEAKER,
];

/// The positions where a win exists.
#[allow(
    clippy::too_many_lines,
    reason = "a table of positions, one entry each"
)]
fn win_positions() -> Vec<Position> {
    let main = Scenario::setup().library(P0, &DEEP).library(P1, &DEEP);
    let seer_vs_guide = main
        .battlefield(P0, &[THOUGHT_KNOT_SEER, PLAINS])
        .battlefield(P1, &[GUIDE_OF_SOULS])
        .life(P1, 3);
    vec![
        // The three Doomsday budgets allow about twice the measured steps with ties
        // broken by card index (783, 467 and 1,831).
        Position {
            name: "Doomsday this turn: Ritual, Oracle, two Street Wraith",
            setup: doomsday(
                "Ritual, Doomsday, Oracle and two Street Wraith",
                &[UNDERGROUND_SEA, ISLAND, SWAMP, UNDERGROUND_SEA],
                &[
                    DARK_RITUAL,
                    DOOMSDAY,
                    THASSAS_ORACLE,
                    STREET_WRAITH,
                    STREET_WRAITH,
                ],
            ),
            line: None,
            settings: settings(0, 1_600, 40),
            want: Want::Win,
        },
        Position {
            name: "Doomsday next turn: Ritual, Brainstorm, a land",
            setup: doomsday(
                "Ritual into Doomsday with Brainstorm and a land in hand",
                &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
                &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
            ),
            line: None,
            settings: settings(2, 1_000, 40),
            want: Want::Win,
        },
        Position {
            name: "Doomsday this turn: Ritual, Oracle, three Street Wraith",
            setup: doomsday(
                "Ritual, Doomsday, Oracle and three Street Wraith",
                &[UNDERGROUND_SEA, ISLAND, SWAMP, UNDERGROUND_SEA],
                &[
                    DARK_RITUAL,
                    DOOMSDAY,
                    THASSAS_ORACLE,
                    STREET_WRAITH,
                    STREET_WRAITH,
                    STREET_WRAITH,
                ],
            ),
            line: None,
            settings: settings(0, 4_000, 40),
            want: Want::Win,
        },
        Position {
            name: "Show and Tell into Omniscience and Acererak",
            setup: main
                .titled("Show and Tell, Omniscience and Acererak in hand")
                .battlefield(P0, &[TROPICAL_ISLAND, ISLAND, SWAMP])
                .hand(P0, &[SHOW_AND_TELL, OMNISCIENCE, ACERERAK_THE_ARCHLICH]),
            line: Some(SHOW_LINE),
            settings: settings(0, 3_000, 12),
            want: Want::Win,
        },
        Position {
            name: "Omniscience in play with Acererak in hand",
            setup: main
                .titled("Omniscience in play, Acererak in hand")
                .battlefield(P0, &[OMNISCIENCE, TROPICAL_ISLAND])
                .hand(P0, &[ACERERAK_THE_ARCHLICH, ATRAXA_GRAND_UNIFIER]),
            line: Some(OMNI_LINE),
            settings: settings(0, 3_000, 12),
            want: Want::Win,
        },
        Position {
            name: "Natural Order into Craterhoof Behemoth",
            setup: main
                .titled("Natural Order for Craterhoof with four more creatures")
                .battlefield(P0, &HOOF_MANA)
                .hand(P0, &[NATURAL_ORDER])
                .library(
                    P0,
                    &[ISLAND, CRATERHOOF_BEHEMOTH, ISLAND, ISLAND, ISLAND, ISLAND],
                ),
            line: Some(ORDER_LINE),
            settings: settings(0, 3_000, 20),
            want: Want::Win,
        },
        Position {
            name: "Green Sun's Zenith for 8 into Craterhoof Behemoth",
            setup: main
                .titled("Green Sun's Zenith for Craterhoof off Gaea's Cradle")
                .battlefield(
                    P0,
                    &[
                        GAEAS_CRADLE,
                        FOREST,
                        FOREST,
                        FOREST,
                        FOREST,
                        FORMIDABLE_SPEAKER,
                        FORMIDABLE_SPEAKER,
                        FORMIDABLE_SPEAKER,
                        FORMIDABLE_SPEAKER,
                        FORMIDABLE_SPEAKER,
                    ],
                )
                .hand(P0, &[GREEN_SUNS_ZENITH])
                .library(
                    P0,
                    &[ISLAND, CRATERHOOF_BEHEMOTH, ISLAND, ISLAND, ISLAND, ISLAND],
                ),
            line: Some(ZENITH_LINE),
            settings: settings(0, 14_000, 20),
            want: Want::Win,
        },
        Position {
            name: "Jace, Wielder of Mysteries over a two-card library",
            setup: Scenario::new("Jace with two cards left in the library")
                .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
                .hand(P0, &[JACE_WIELDER_OF_MYSTERIES])
                .library(P0, &[ISLAND, ISLAND])
                .library(P1, &DEEP),
            line: Some(JACE_LINE),
            settings: settings(0, 100, 12),
            want: Want::Win,
        },
        Position {
            name: "Combat: Swords removes the only blocker",
            setup: seer_vs_guide
                .titled("Swords on the lone blocker")
                .hand(P0, &[SWORDS_TO_PLOWSHARES]),
            line: Some(C1_LINE),
            settings: settings(0, 300, 12),
            want: Want::Win,
        },
        Position {
            name: "Combat: Swords and Fatal Push remove two blockers",
            setup: main
                .titled("Two removal spells for two blockers")
                .battlefield(P0, &[THOUGHT_KNOT_SEER, REALITY_SMASHER, PLAINS, SWAMP])
                .hand(P0, &[SWORDS_TO_PLOWSHARES, FATAL_PUSH])
                .battlefield(P1, &[GUIDE_OF_SOULS, OCELOT_PRIDE])
                .life(P1, 8),
            line: Some(C2_LINE),
            settings: settings(0, 7_000, 16),
            want: Want::Win,
        },
        Position {
            name: "Thassa's Oracle over an empty library",
            setup: Scenario::new("Oracle with nothing left to draw")
                .battlefield(P0, &[ISLAND, ISLAND])
                .hand(P0, &[THASSAS_ORACLE])
                .library(P0, &[])
                .library(P1, &DEEP),
            line: Some(ORACLE_LINE),
            settings: settings(0, 100, 8),
            want: Want::Win,
        },
        Position {
            name: "Orcish Bowmasters against an opponent on one life",
            setup: main
                .titled("Bowmasters pings the last point of life")
                .battlefield(P0, &[SWAMP, SWAMP])
                .hand(P0, &[ORCISH_BOWMASTERS])
                .life(P1, 1),
            line: Some(BOWMASTERS_LINE),
            settings: settings(0, 100, 8),
            want: Want::Win,
        },
    ]
}

/// The positions where no win exists.
#[allow(
    clippy::too_many_lines,
    reason = "a table of positions, one entry each"
)]
fn no_win_positions() -> Vec<Position> {
    let main = Scenario::setup().library(P0, &DEEP).library(P1, &DEEP);
    vec![
        Position {
            name: "No win: Doomsday a mana short",
            setup: doomsday(
                "Doomsday with two lands",
                &[SWAMP, UNDERGROUND_SEA],
                &[DOOMSDAY, THASSAS_ORACLE, STREET_WRAITH, STREET_WRAITH],
            ),
            line: None,
            settings: settings(0, 100_000, 20),
            want: Want::NoWin,
        },
        Position {
            name: "No win: the haste attacker is an unknown draw",
            setup: main
                .titled("Brainstorm might find Reality Smasher")
                .battlefield(
                    P0,
                    &[
                        THOUGHT_KNOT_SEER,
                        ISLAND,
                        ANCIENT_TOMB,
                        ANCIENT_TOMB,
                        ANCIENT_TOMB,
                    ],
                )
                .hand(P0, &[BRAINSTORM])
                .library(
                    P0,
                    &[REALITY_SMASHER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
                )
                .life(P1, 9),
            line: None,
            settings: settings(0, 200_000, 12),
            want: Want::NoWin,
        },
        Position {
            name: "No win: the only win is the opponent's",
            setup: main
                .titled("The opponent holds the Oracle over a one-card library")
                .battlefield(P0, &[ISLAND, ISLAND])
                .hand(P0, &[ISLAND])
                .battlefield(P1, &[ISLAND, ISLAND])
                .hand(P1, &[THASSAS_ORACLE])
                .library(P1, &[ISLAND]),
            line: None,
            settings: settings(0, 100_000, 12),
            want: Want::NoWin,
        },
        Position {
            name: "No win: midgame, Eldrazi against Ajani's side",
            setup: main
                .titled("Eldrazi board against Ocelot Pride")
                .battlefield(
                    P0,
                    &[
                        THOUGHT_KNOT_SEER,
                        REALITY_SMASHER,
                        ANCIENT_TOMB,
                        ELDRAZI_TEMPLE,
                    ],
                )
                .hand(P0, &[CHALICE_OF_THE_VOID, LOTUS_PETAL])
                .battlefield(P1, &[OCELOT_PRIDE, GUIDE_OF_SOULS, PLAINS, SWAMP, PLAINS])
                .hand(P1, &[SWORDS_TO_PLOWSHARES]),
            line: None,
            settings: settings(2, 300_000, 12),
            want: Want::NoWin,
        },
        Position {
            name: "No win: midgame, green creatures against a Bowmasters",
            setup: main
                .titled("Elves against Bowmasters")
                .battlefield(
                    P0,
                    &[LLANOWAR_ELVES, BADGERMOLE_CUB, FOREST, FOREST, FOREST],
                )
                .hand(P0, &[QUIRION_RANGER, ALLOSAURUS_SHEPHERD])
                .battlefield(P1, &[ORCISH_BOWMASTERS, SWAMP, SWAMP, UNDERGROUND_SEA])
                .hand(P1, &[FATAL_PUSH]),
            line: None,
            settings: settings(2, 300_000, 12),
            want: Want::NoWin,
        },
        Position {
            name: "No win: midgame, Aluren without Acererak",
            setup: main
                .titled("Aluren and Atraxa with the loop's creature missing")
                .battlefield(P0, &[ALUREN, TROPICAL_ISLAND, ISLAND, SWAMP])
                .hand(P0, &[ATRAXA_GRAND_UNIFIER, BRAINSTORM])
                .battlefield(P1, &[PLAINS, PLAINS, MOUNTAIN, GUIDE_OF_SOULS])
                .hand(P1, &[SWORDS_TO_PLOWSHARES]),
            line: None,
            settings: settings(2, 300_000, 12),
            want: Want::NoWin,
        },
    ]
}

/// The prover's answer from the scenario's first decision: whether it proved a win, and the
/// engine steps it spent.
fn prove(scenario: &Scenario, settings: ProveSettings) -> (bool, u64) {
    let (t, mut s): (_, State) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut vellum_engine::Replay) else {
        panic!("the game is over before it starts");
    };
    assert_eq!(d.decider, P0);
    let mut x = Scratch::new();
    let proof = Prover::new(&t, P0, settings).prove(&s, &d, &mut x);
    (proof.is_some(), x.counts.decision_work())
}

#[test]
fn the_prover_proves_the_wins_and_only_the_wins() {
    let mut positions = win_positions();
    positions.extend(no_win_positions());
    // First check each hand-played line wins, so that a miss below is the prover's.
    let mut broken = Vec::new();
    for p in &positions {
        if let Some(line) = p.line
            && let Err(e) = vellum_scenario::run(&CARDS, &p.setup.actions(line))
        {
            broken.push(format!("{}: {e}", p.name));
        }
    }
    assert!(
        broken.is_empty(),
        "hand-played lines fail:\n{}",
        broken.join("\n")
    );
    let (mut proved, mut wins) = (0, 0);
    let (mut missed, mut false_proofs) = (Vec::new(), Vec::new());
    println!(
        "{:<64} {:>7} {:>12} {:>12}",
        "position", "proved", "steps", "budget"
    );
    for p in &positions {
        let (found, steps) = prove(&p.setup, p.settings);
        println!(
            "{:<64} {:>7} {:>12} {:>12}",
            p.name, found, steps, p.settings.steps
        );
        match p.want {
            Want::Win => {
                wins += 1;
                proved += usize::from(found);
                if !found {
                    missed.push(p.name);
                }
            }
            Want::NoWin if found => false_proofs.push(p.name),
            Want::NoWin => {}
        }
    }
    println!("proved {proved} of {wins} win positions");
    assert!(
        false_proofs.is_empty(),
        "proved a win that is not there: {false_proofs:?}"
    );
    assert!(
        missed.is_empty(),
        "the prover missed wins at their budgets: {missed:?}"
    );
    assert!(proved >= 10, "proved only {proved} of {wins} win positions");
}
