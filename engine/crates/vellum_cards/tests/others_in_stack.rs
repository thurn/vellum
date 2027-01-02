//! Abilities about one of several identical tokens that say "another" or "each other", in a
//! `Large` game, where one slot stands for all of the tokens.

use crate::million_tokens::{
    choose, first_main, large_game, options, put_card, put_token_stack, total_by_name,
};
use vellum_cards::names;
use vellum_engine::ids::Seat;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, TurnStep,
    Zone, apply, next,
};

const ZOMBIE: &str = "Zombie Token";

/// A game in which P0 has `watcher` and has just cast Stir the Sands, which creates three Zombies.
/// They share one slot if `stacked`.
fn three_zombies_beside(watcher: &'static str, stacked: bool) -> (GameTable, State<Large>) {
    let (t, _) = large_game(
        &[(1, watcher), (1, names::STIR_THE_SANDS), (20, names::SWAMP)],
        &[(20, names::PLAINS)],
    );
    let t = if stacked { t } else { t.without_batches() };
    let mut s = first_main(&t);
    put_card(&t, &mut s, Seat::P0, watcher, Zone::Battlefield);
    let spell = put_card(&t, &mut s, Seat::P0, names::STIR_THE_SANDS, Zone::Hand);
    for _ in 0..6 {
        let library = s.library(Seat::P0).iter().copied();
        let swamp = library
            .chain(s.hand_by_definition(Seat::P0).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == names::SWAMP)
            .expect("a Swamp to put down");
        s.board().place(swamp, Zone::Battlefield).unwrap();
    }
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
    );
    (t, s)
}

/// How many Zombies are left of three that enter beside `watcher`, once each trigger has resolved.
/// The first question that asks "yes or no" is answered "yes" and each later one "no".
fn zombies_left(watcher: &'static str, stacked: bool) -> u64 {
    let (t, mut s) = three_zombies_beside(watcher, stacked);
    let mut agreed = false;
    loop {
        let d = decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            return total_by_name(&t, &s, ZOMBIE);
        }
        if d.kind == DecisionKind::YesNo {
            let answer = if agreed { Opt::No } else { Opt::Yes };
            agreed = true;
            choose(&t, &mut s, &d, |opt| opt == answer);
        } else {
            pass(&t, &mut s);
        }
    }
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(over) => panic!("the game ended: {over:?}"),
    }
}

/// Passes, or takes the first answer, such as the first permanent, to a question that has no pass.
fn pass(t: &GameTable, s: &mut State<Large>) {
    let d = decide(t, s);
    let at = options(&d)
        .position(|opt| matches!(opt, Opt::Pass | Opt::Done))
        .unwrap_or(0);
    apply(s, t, &mut Scratch::new(), &mut Replay, Choice::at(at));
}

/// The first trigger returns one Zombie other than its own, and the other triggers return none.
#[test]
fn cloudstone_curio_returns_another_token_of_the_stack() {
    for stacked in [false, true] {
        assert_eq!(
            zombies_left(names::CLOUDSTONE_CURIO, stacked),
            2,
            "{stacked}"
        );
    }
}

/// The first trigger destroys the two other Zombies. The next, whose own Zombie is gone, still
/// knows its color and destroys the last one.
#[test]
fn spreading_plague_destroys_the_other_tokens_of_the_stack() {
    for stacked in [false, true] {
        assert_eq!(
            zombies_left(names::SPREADING_PLAGUE, stacked),
            0,
            "{stacked}"
        );
    }
}

/// Each Zombie sees two others enter with it, so all three trigger. The first to resolve is
/// exiled, and then no Zombie has two others.
#[test]
fn portcullis_counts_the_other_tokens_of_the_stack() {
    for stacked in [false, true] {
        assert_eq!(zombies_left(names::PORTCULLIS, stacked), 2, "{stacked}");
    }
}

/// Attacks with three 1/1 Monks beside Shared Animosity. Each gets +2/+0 for the two others, so
/// the defending player loses nine life.
#[test]
fn shared_animosity_counts_the_other_attackers_of_the_stack() {
    let (t, mut s) = large_game(
        &[
            (1, names::SHARED_ANIMOSITY),
            (1, names::MONASTERY_MENTOR),
            (20, names::MOUNTAIN),
        ],
        &[(20, names::PLAINS)],
    );
    put_card(
        &t,
        &mut s,
        Seat::P0,
        names::SHARED_ANIMOSITY,
        Zone::Battlefield,
    );
    put_token_stack(&t, &mut s, Seat::P0, "Monk Token", 3);
    let life = s.player(Seat::P1).life();
    while s.turn().step() != TurnStep::PostcombatMain {
        let d = decide(&t, &mut s);
        match options(&d).find(|opt| matches!(opt, Opt::AttackAll(_))) {
            Some(attack) => choose(&t, &mut s, &d, |opt| opt == attack),
            None => pass(&t, &mut s),
        }
    }
    assert_eq!(life - s.player(Seat::P1).life(), 9);
}

/// With Forgotten Ancient holding one +1/+1 counter beside three Grizzly Bears tokens, choosing 0
/// counters for each token still leaves the counter to move, so the player is asked about all
/// three tokens whether they share a slot or occupy separate ones.
#[test]
fn forgotten_ancient_asks_about_each_token_when_given_zero() {
    use vellum_engine::state::CounterKind;
    for stacked in [false, true] {
        let (t, _) = large_game(
            &[
                (1, "Forgotten Ancient"),
                (1, names::GRIZZLY_BEARS),
                (20, names::FOREST),
            ],
            &[(20, names::PLAINS)],
        );
        let t = if stacked { t } else { t.without_batches() };
        let mut s = first_main(&t);
        let ancient = put_card(&t, &mut s, Seat::P0, "Forgotten Ancient", Zone::Battlefield);
        s.board()
            .set_counters(ancient, CounterKind::PlusOne, 1)
            .unwrap();
        put_token_stack(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, 3);
        let mut asked = 0;
        let start_turn = s.turn().number();
        while s.turn().number() <= start_turn + 2 {
            let d = decide(&t, &mut s);
            if d.kind == DecisionKind::Mode && d.player == Seat::P0 {
                asked += 1;
                choose(&t, &mut s, &d, |opt| opt == Opt::Number(0));
            } else {
                pass(&t, &mut s);
            }
            if asked > 0 && d.kind == DecisionKind::Priority && s.stack().is_empty() {
                break;
            }
        }
        assert_eq!(asked, 3, "stacked={stacked}");
    }
}

/// Activating Prosperous Partnership's "Tap three untapped creatures you control" with four
/// identical Grizzly Bears tokens in one slot peels each picked token off the stack so the player
/// can pay all three and create a Treasure token.
#[test]
fn prosperous_partnership_taps_three_stacked_tokens() {
    let (t, _) = large_game(
        &[
            (1, "Prosperous Partnership"),
            (1, names::GRIZZLY_BEARS),
            (10, names::PLAINS),
        ],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    let partnership = put_card(
        &t,
        &mut s,
        Seat::P0,
        "Prosperous Partnership",
        Zone::Battlefield,
    );
    put_token_stack(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, 4);
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Activate { slot, .. } if slot == partnership),
    );
    // The engine asks to choose the three tokens and creates a Treasure once paid.
    loop {
        let d = decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        if d.kind == DecisionKind::ChooseObject {
            apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
        } else {
            pass(&t, &mut s);
        }
    }
    assert_eq!(total_by_name(&t, &s, "Treasure Token"), 1);
}

/// With Propagator Drone granting evolve to creature tokens you control, creating three 2/2
/// Knight tokens together (e.g. via Waylay) does not trigger evolve on the Knights themselves:
/// reading `Amount::Power(Objects::TriggeredOn)` in evolve's intervening "if" checks one token's
/// power (2), not the stacked slot's total power (6).
#[test]
fn propagator_drone_does_not_evolve_identical_stacked_tokens() {
    let (t, _) = large_game(
        &[(1, "Propagator Drone"), (1, "Waylay"), (10, names::PLAINS)],
        &[(20, names::PLAINS)],
    );
    let mut s = first_main(&t);
    put_card(&t, &mut s, Seat::P0, "Propagator Drone", Zone::Battlefield);
    let waylay = put_card(&t, &mut s, Seat::P0, "Waylay", Zone::Hand);
    for _ in 0..3 {
        put_card(&t, &mut s, Seat::P0, names::PLAINS, Zone::Battlefield);
    }
    let d = decide(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == waylay),
    );
    // Resolve Waylay and any triggers.
    loop {
        let d = decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        pass(&t, &mut s);
    }
    let knights: Vec<_> = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(&t, slot) == "Knight Token")
        .collect();
    assert!(!knights.is_empty());
    for slot in knights {
        assert_eq!(
            s.counters_of(slot, vellum_card::CounterKind::PlusOne),
            0,
            "a 2/2 Knight entering with identical 2/2 Knights must not evolve"
        );
    }
}

/// With Geralf, the Fleshwright on the battlefield, creating two Tombspawn Zombie tokens together
/// (via Tombstone Stairwell) puts one +1/+1 counter on each Tombspawn, never two on one and zero
/// on the other.
#[test]
fn geralf_puts_one_counter_on_each_tombspawn_in_a_stack() {
    let (t, _) = large_game(
        &[
            (1, "Geralf, the Fleshwright"),
            (1, "Tombstone Stairwell"),
            (2, names::GRIZZLY_BEARS),
            (10, names::SWAMP),
        ],
        &[(20, names::SWAMP)],
    );
    let mut s = first_main(&t);
    put_card(
        &t,
        &mut s,
        Seat::P0,
        "Geralf, the Fleshwright",
        Zone::Battlefield,
    );
    put_card(
        &t,
        &mut s,
        Seat::P0,
        "Tombstone Stairwell",
        Zone::Battlefield,
    );
    put_card(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, Zone::Graveyard);
    put_card(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, Zone::Graveyard);
    let start_turn = s.turn().number();
    while s.turn().number() < start_turn + 1 {
        let _d = decide(&t, &mut s);
        pass(&t, &mut s);
    }
    loop {
        let d = decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() && s.triggers().is_empty() {
            break;
        }
        pass(&t, &mut s);
    }
    let mut counts = Vec::new();
    for &slot in s.battlefield() {
        if s.definition_name(&t, slot) == "Tombspawn" && s.controller(slot) == Seat::P0 {
            let c = s.counters_of(slot, vellum_card::CounterKind::PlusOne);
            for _ in 0..s.multiplicity(slot) {
                counts.push(c);
            }
        }
    }
    assert_eq!(counts, vec![1, 1], "each Tombspawn gets one +1/+1 counter");
}

/// If one Tombspawn token is split off its stack (for example, tapped to pay a crew cost) while
/// Geralf, the Fleshwright's triggered ability is on the stack waiting to put a +1/+1 counter on
/// each entering Zombie, both Tombspawn still receive one counter each rather than two on one
/// and zero on the other.
#[test]
fn geralf_shares_counters_when_one_tombspawn_splits_before_resolution() {
    let (t, _) = large_game(
        &[
            (1, "Geralf, the Fleshwright"),
            (1, "Tombstone Stairwell"),
            (1, "Opt"),
            (2, names::GRIZZLY_BEARS),
            (10, names::SWAMP),
            (4, names::ISLAND),
        ],
        &[(20, names::SWAMP)],
    );
    let mut s = first_main(&t);
    put_card(
        &t,
        &mut s,
        Seat::P0,
        "Geralf, the Fleshwright",
        Zone::Battlefield,
    );
    put_card(
        &t,
        &mut s,
        Seat::P0,
        "Tombstone Stairwell",
        Zone::Battlefield,
    );
    put_card(&t, &mut s, Seat::P0, "Opt", Zone::Hand);
    put_card(&t, &mut s, Seat::P0, names::ISLAND, Zone::Battlefield);
    put_card(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, Zone::Graveyard);
    put_card(&t, &mut s, Seat::P0, names::GRIZZLY_BEARS, Zone::Graveyard);
    let start_turn = s.turn().number();
    let mut did_split = false;
    while s.turn().number() <= start_turn + 2 {
        let _d = decide(&t, &mut s);
        let stacked = s.battlefield().iter().copied().find(|&slot| {
            s.definition_name(&t, slot) == "Tombspawn"
                && s.controller(slot) == Seat::P0
                && s.multiplicity(slot) == 2
        });
        if !did_split
            && let Some(slot) = stacked
            && s.stack().iter().any(|e| {
                e.source()
                    .is_some_and(|src| s.definition_name(&t, src.slot) == "Geralf, the Fleshwright")
            })
        {
            s.split_token_first(&mut vellum_engine::event::Sink::off(), slot, 1)
                .unwrap();
            did_split = true;
        }
        pass(&t, &mut s);
        if did_split && s.stack().is_empty() && s.triggers().is_empty() {
            break;
        }
    }
    assert!(
        did_split,
        "should have split Tombspawn stack while Geralf trigger was on the stack"
    );
    let mut counts = Vec::new();
    for &slot in s.battlefield() {
        if s.definition_name(&t, slot) == "Tombspawn" && s.controller(slot) == Seat::P0 {
            let c = s.counters_of(slot, vellum_card::CounterKind::PlusOne);
            for _ in 0..s.multiplicity(slot) {
                counts.push(c);
            }
        }
    }
    counts.sort_unstable();
    assert_eq!(counts, vec![1, 1], "each Tombspawn gets one +1/+1 counter");
}
