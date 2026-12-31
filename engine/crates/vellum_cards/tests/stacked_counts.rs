//! What counts the objects a stack of identical tokens holds, which a large game keeps in one
//! slot: each token is an object of its own (see CR 111.1).

use crate::million_tokens::{choose, large_game, options, put_card, put_token_stack};
use vellum_cards::names;
use vellum_engine::card::Purpose;
use vellum_engine::ids::Seat;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, TurnStep,
    Zone, apply, next,
};

/// A game in which each player has `lands` basic lands, `hands` in hand and `permanents` on the
/// battlefield.
fn game(
    hands: [&[&'static str]; 2],
    permanents: [&[&'static str]; 2],
    lands: &'static str,
) -> (GameTable, State<Large>) {
    let decks = [0, 1].map(|p| {
        let mut deck: Vec<(u8, &str)> = (hands[p].iter().chain(permanents[p]))
            .map(|&name| (1, name))
            .collect();
        deck.push((30, lands));
        deck
    });
    let (t, mut s) = large_game(&decks[0], &decks[1]);
    for player in [Seat::P0, Seat::P1] {
        for _ in 0..10 {
            put_card(&t, &mut s, player, lands, Zone::Battlefield);
        }
        for name in permanents[player.index()] {
            put_card(&t, &mut s, player, name, Zone::Battlefield);
        }
        for name in hands[player.index()] {
            put_card(&t, &mut s, player, name, Zone::Hand);
        }
    }
    (t, s)
}

/// Has player 0 cast `spell` and answers every decision with what `answer` accepts, or else
/// passes or takes the first option, until the stack is empty again. Each target chosen is the
/// next candidate, so that several triggers don't share one. Returns the decisions.
fn cast(
    t: &GameTable,
    s: &mut State<Large>,
    spell: &str,
    mut answer: impl FnMut(&Decision<Large>, Opt<Large>) -> bool,
) -> Vec<Decision<Large>> {
    let mut cast = false;
    let mut asked = Vec::new();
    let mut targets = 0;
    for _ in 0..300 {
        let Step::Decide(d) = next(s, t, &mut Scratch::new(), &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        if cast && s.stack().is_empty() && d.kind == DecisionKind::Priority {
            return asked;
        }
        asked.push(d.clone());
        if options(&d).next().is_none() {
            let mut choice = 0;
            if d.kind == DecisionKind::Target {
                choice = targets;
                targets += 1;
            }
            apply(s, t, &mut Scratch::new(), &mut Replay, Choice(choice));
            continue;
        }
        let wanted = if d.kind == DecisionKind::Priority && !cast {
            let found = options(&d).find(
                |&opt| matches!(opt, Opt::Cast { slot, .. } if s.definition_name(t, slot) == spell),
            );
            cast = found.is_some();
            found
        } else {
            options(&d).find(|&opt| answer(&d, opt))
        };
        let fallback = options(&d).find(|opt| matches!(opt, Opt::Pass | Opt::Done));
        let choice = wanted.or(fallback).or_else(|| options(&d).next()).unwrap();
        choose(t, s, &d, |opt| opt == choice);
    }
    panic!("the spell did not resolve");
}

/// Two 3/3 Goblin tokens enter together. Neither has power greater than each other creature's,
/// since the other one ties it.
#[test]
fn a_token_that_ties_one_of_its_own_stack_has_not_the_greatest_power() {
    let anthem = names::GLORIOUS_ANTHEM;
    let (t, mut s) = game(
        [&[names::DRAGON_FODDER], &[]],
        [&[anthem, anthem], &[names::SELVALA_HEART_OF_THE_WILDS]],
        names::MOUNTAIN,
    );
    let before = s.library(Seat::P0).len();
    let asked = cast(&t, &mut s, names::DRAGON_FODDER, |_, opt| opt == Opt::Yes);
    assert!(asked.iter().all(|d| d.kind != DecisionKind::YesNo));
    assert_eq!(s.library(Seat::P0).len(), before);
}

/// "Whenever a spell or ability an opponent controls destroys a noncreature permanent you
/// control": each of three Treasures is one.
#[test]
fn each_destroyed_token_of_a_stack_triggers() {
    let (t, mut s) = game(
        [&[names::SHATTERSTORM], &[names::STRIKE_IT_RICH]],
        [&[], &[names::KARMIC_JUSTICE]],
        names::MOUNTAIN,
    );
    put_token_stack(&t, &mut s, Seat::P1, "Treasure Token", 3);
    let permanents = |s: &State<Large>| {
        (s.battlefield().iter())
            .filter(|&&slot| s.controller(slot) == Seat::P0)
            .count()
    };
    let before = permanents(&s);
    cast(&t, &mut s, names::SHATTERSTORM, |_, opt| opt == Opt::Yes);
    assert_eq!(before - permanents(&s), 3);
}

/// The question of which pile is destroyed counts every creature in the two piles.
#[test]
fn piles_of_creatures_count_each_token_of_a_stack() {
    let (t, mut s) = game(
        [&[names::DO_OR_DIE], &[names::DRAGON_FODDER]],
        [&[], &[]],
        names::SWAMP,
    );
    put_token_stack(&t, &mut s, Seat::P1, "Goblin Token", 5);
    let mut picked = false;
    let asked = cast(&t, &mut s, names::DO_OR_DIE, |d, opt| {
        let pick = !picked && d.prompt.purpose == Purpose::SeparateRevealed;
        let pick = pick && matches!(opt, Opt::Object(_));
        picked |= pick;
        pick || opt == Opt::Player(Seat::P1)
    });
    let pile = (asked.iter())
        .find(|d| d.prompt.purpose == Purpose::ChooseRevealedPile)
        .expect("a pile is chosen");
    assert_eq!(pile.prompt.count, 5);
}

/// "Whenever a creature with flying you control enters, you may have it fight": each of two
/// Spirit tokens that enter together is such a creature.
#[test]
fn that_creature_is_one_token_of_the_stack_that_entered() {
    let (t, mut s) = game(
        [&[names::FRONTIER_SIEGE, names::MIDNIGHT_HAUNTING], &[]],
        [&[names::FOREST], &[names::GRIZZLY_BEARS]],
        names::PLAINS,
    );
    let dragons = |_: &Decision<Large>, opt| opt == Opt::Number(1);
    cast(&t, &mut s, names::FRONTIER_SIEGE, dragons);
    let asked = cast(&t, &mut s, names::MIDNIGHT_HAUNTING, |_, opt| {
        opt == Opt::Yes
    });
    let fights = asked.iter().filter(|d| d.kind == DecisionKind::YesNo);
    assert_eq!(fights.count(), 2);
}

/// Sheltering Ancient's cumulative upkeep puts a +1/+1 counter on a creature an opponent
/// controls: one token of a stack, not every token in it.
#[test]
fn a_counter_put_on_a_creature_goes_to_one_token_of_a_stack() {
    let (t, mut s) = game(
        [&[], &[names::DRAGON_FODDER]],
        [&[names::SHELTERING_ANCIENT], &[]],
        names::FOREST,
    );
    put_token_stack(&t, &mut s, Seat::P1, "Goblin Token", 3);
    let start = s.turn().number();
    for _ in 0..300 {
        let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        let active = s.turn().active();
        if active == Seat::P0
            && s.turn().number() > start
            && s.turn().step() == TurnStep::PrecombatMain
        {
            break;
        }
        let yes = options(&d).position(|opt| opt == Opt::Yes || opt == Opt::Pass);
        let choice = Choice::at(yes.unwrap_or(0));
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, choice);
    }
    let goblins: Vec<(u64, i64)> = (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == Seat::P1 && s.derived(slot).power > 0)
        .map(|&slot| (s.multiplicity(slot), s.derived(slot).power))
        .collect();
    let with_power = |power| {
        (goblins.iter())
            .filter(|&&(_, p)| p == power)
            .map(|&(tokens, _)| tokens)
            .sum::<u64>()
    };
    assert_eq!((with_power(1), with_power(2)), (2, 1), "{goblins:?}");
}

/// March of the Multitudes, {X}{G}{W}{W} with convoke, beside ten Swamps, Ashnod's Altar and a
/// stack of three Avacyn's Pilgrim tokens, each a green creature that makes {W}. The most X is
/// 14: two Pilgrims tap for {W} and are then sacrificed for {C}{C} each, and the third is tapped
/// for convoke, as green.
#[test]
fn a_stack_pays_both_ways_beside_an_outlet() {
    let (t, mut s) = game(
        [
            &[names::MARCH_OF_THE_MULTITUDES, names::AVACYNS_PILGRIM],
            &[],
        ],
        [&[names::ASHNODS_ALTAR], &[]],
        names::SWAMP,
    );
    put_token_stack(&t, &mut s, Seat::P0, names::AVACYNS_PILGRIM, 3);
    let decide = |s: &mut State<Large>| match next(s, &t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    };
    let d = decide(&mut s);
    let march = options(&d).find(|&opt| {
        matches!(opt, Opt::Cast { slot, .. }
            if s.definition_name(&t, slot) == names::MARCH_OF_THE_MULTITUDES)
    });
    choose(&t, &mut s, &d, |opt| Some(opt) == march);
    let d = decide(&mut s);
    let most = options(&d)
        .filter_map(|opt| match opt {
            Opt::Number(n) => Some(n),
            _ => None,
        })
        .max();
    assert_eq!(most, Some(14), "{:?}", d.kind);
}
