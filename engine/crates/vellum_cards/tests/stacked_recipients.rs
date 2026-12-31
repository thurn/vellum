//! Noncombat damage to a stack of identical tokens, which a large game keeps as one object: each token
//! is a permanent of its own (see CR 111.1), so every total of "the damage dealt" counts each of them.

use crate::million_tokens::{choose, large_game, options, put_card, put_token_stack};
use vellum_card::ObjectAbility;
use vellum_cards::names;
use vellum_engine::ids::{LargeSlot, Seat};
use vellum_engine::{
    Choice, DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, Zone, apply, next,
};

const GOBLIN: &str = names::RAGING_GOBLIN;

/// A game in which player 0 has `mine` on the battlefield, `spells` in hand and ten of each of the
/// `lands`, and player 1 has a stack of five 1/1 red [`GOBLIN`] tokens, `theirs` in hand and ten
/// Plains. Returns the stack too.
fn game(
    mine: &[&'static str],
    spells: &[&'static str],
    lands: [&'static str; 2],
    theirs: &[&'static str],
) -> (GameTable, State<Large>, LargeSlot) {
    let cards = |names: &[&'static str]| -> Vec<(u8, &'static str)> {
        names.iter().map(|&name| (1, name)).collect()
    };
    let mut first = cards(mine);
    first.extend(cards(spells));
    first.extend(lands.map(|land| (20, land)));
    let mut second = cards(theirs);
    second.extend([(1, GOBLIN), (30, names::PLAINS)]);
    let (t, mut s) = large_game(&first, &second);
    for land in lands {
        put_lands(&t, &mut s, Seat::P0, land);
    }
    put_lands(&t, &mut s, Seat::P1, names::PLAINS);
    for name in mine {
        put_card(&t, &mut s, Seat::P0, name, Zone::Battlefield);
    }
    for name in spells {
        put_card(&t, &mut s, Seat::P0, name, Zone::Hand);
    }
    for name in theirs {
        put_card(&t, &mut s, Seat::P1, name, Zone::Hand);
    }
    let stack = put_token_stack(&t, &mut s, Seat::P1, GOBLIN, 5);
    (t, s, stack)
}

fn put_lands(t: &GameTable, s: &mut State<Large>, player: Seat, land: &str) {
    for _ in 0..10 {
        let slot = (s.library(player).iter().copied())
            .find(|&slot| s.definition_name(t, slot) == land)
            .expect("a land in the library");
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
}

/// Has the players do each of `plays` in turn, a spell cast or an ability activated, with X equal to
/// `x`, and choose one of `targets` where one is offered, until all of it has resolved.
fn play(
    t: &GameTable,
    s: &mut State<Large>,
    plays: &[&str],
    x: impl Fn(Seat) -> u64,
    targets: &[Opt<Large>],
) {
    let mut left = plays;
    for _ in 0..300 {
        let Step::Decide(d) = next(s, t, &mut Scratch::new(), &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        if left.is_empty() && s.stack().is_empty() && d.kind == DecisionKind::Priority {
            return;
        }
        // A payment plan or an order of triggers, which offers no options: the first will do.
        if options(&d).next().is_none() {
            apply(s, t, &mut Scratch::new(), &mut Replay, Choice(0));
            continue;
        }
        let played = |opt: &Opt<Large>| match *opt {
            Opt::Cast { slot, .. }
            | Opt::Activate {
                slot,
                ability: ObjectAbility::Own(_),
            } => left.first() == Some(&s.definition_name(t, slot)),
            _ => false,
        };
        let wanted = if d.kind == DecisionKind::Priority {
            options(&d).find(played)
        } else {
            options(&d).find(|opt| targets.contains(opt) || *opt == Opt::Number(x(d.player)))
        };
        if d.kind == DecisionKind::Priority && wanted.is_some() {
            left = &left[1..];
        }
        let fallback = options(&d).find(|opt| matches!(opt, Opt::Pass | Opt::Done));
        let choice = wanted.or(fallback).or_else(|| options(&d).next()).unwrap();
        choose(t, s, &d, |opt| opt == choice);
    }
    panic!("the spells did not resolve");
}

fn life(s: &State<Large>, player: Seat) -> i64 {
    s.player(player).life()
}

#[test]
fn life_equal_to_the_damage_dealt_this_way_counts_each_token() {
    let lands = [names::MOUNTAIN, names::PLAINS];
    let (t, mut s, stack) = game(&[], &[names::BRIGHTFLAME], lands, &[]);
    play(
        &t,
        &mut s,
        &[names::BRIGHTFLAME],
        |_| 3,
        &[Opt::Object(stack)],
    );
    assert_eq!(life(&s, Seat::P0), 20 + 5 * 3);
}

/// The shield prevents 3 of the 10 damage, all of that to one token and 1 of that to another, so the
/// tokens are dealt their damage apart.
#[test]
fn damage_to_tokens_split_from_a_stack_by_a_shared_shield_counts() {
    let lands = [names::MOUNTAIN, names::PLAINS];
    let deflection = names::DIVINE_DEFLECTION;
    let (t, mut s, stack) = game(&[], &[names::BRIGHTFLAME], lands, &[deflection]);
    let targets = [Opt::Object(stack), Opt::Player(Seat::P1)];
    let x = |player| if player == Seat::P0 { 2 } else { 3 };
    play(&t, &mut s, &[names::BRIGHTFLAME, deflection], x, &targets);
    assert_eq!((life(&s, Seat::P0), life(&s, Seat::P1)), (27, 17));
}

/// Pyroclasm deals 2 damage to each of the five tokens and to the Grand Master that gives it lifelink.
/// Ajani's Pridemate has the engine keep the gain, to count it as one event.
#[test]
fn lifelink_counts_the_damage_to_each_token() {
    const MASTER: &str = names::SOULFIRE_GRAND_MASTER;
    let lands = [names::MOUNTAIN, names::PLAINS];
    for (mine, gained) in [
        (&[MASTER][..], 5 * 2 + 2),
        (&[MASTER, names::AJANIS_PRIDEMATE], 5 * 2 + 2 + 2),
    ] {
        let (t, mut s, _) = game(mine, &[names::PYROCLASM], lands, &[]);
        play(&t, &mut s, &[names::PYROCLASM], |_| 0, &[]);
        assert_eq!(life(&s, Seat::P0), 20 + gained);
    }
}

/// "Whenever a creature an opponent controls is dealt excess damage, draw a card": each token is a
/// creature dealt 1 more than its toughness.
#[test]
fn each_token_dealt_excess_damage_triggers() {
    let lands = [names::MOUNTAIN, names::PLAINS];
    let aegar = names::AEGAR_THE_FREEZING_FLAME;
    let (t, mut s, _) = game(&[aegar], &[names::PYROCLASM], lands, &[]);
    let before = s.library(Seat::P0).len();
    play(&t, &mut s, &[names::PYROCLASM], |_| 0, &[]);
    assert_eq!(before - s.library(Seat::P0).len(), 5);
}

/// Spiritmonger gets a counter each time it deals damage to a creature.
#[test]
fn a_creature_that_damages_a_stack_triggers_for_each_token() {
    let lands = [names::MOUNTAIN, names::PLAINS];
    let monger = names::SPIRITMONGER;
    let (t, mut s, _) = game(&[monger], &[names::CHANDRAS_IGNITION], lands, &[]);
    let slot = (s.battlefield().iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == monger)
        .unwrap();
    play(
        &t,
        &mut s,
        &[names::CHANDRAS_IGNITION],
        |_| 0,
        &[Opt::Object(slot)],
    );
    assert_eq!({ s.derived(slot).power }, 6 + 5);
}

/// The five tokens and the opponent are dealt 1 damage each. Spinneret and Spiderling triggers on
/// dealing 4 or more in all, and Spirit Link gives life for all of it.
#[test]
fn what_a_creature_deals_in_all_counts_each_token() {
    let lands = [names::MOUNTAIN, names::PLAINS];
    let spider = names::SPINNERET_AND_SPIDERLING;
    let spells = [names::SPIRIT_LINK, names::CHANDRAS_IGNITION];
    let (t, mut s, _) = game(&[spider], &spells, lands, &[]);
    let slot = (s.battlefield().iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == spider)
        .unwrap();
    let before = s.library(Seat::P0).len();
    play(&t, &mut s, &spells, |_| 0, &[Opt::Object(slot)]);
    assert_eq!(life(&s, Seat::P0), 20 + 6);
    assert_eq!(before - s.library(Seat::P0).len(), 1);
}
