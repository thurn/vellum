//! Rolling to visit Attractions ([CR 701.52a]): the roll of each precombat main phase, a roll that an
//! effect makes, what triggers on a visit and on a roll, and the Attractions visited in a turn.
//!
//! [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a

use vellum_card::prelude::*;
use vellum_card::{Tally, TargetKind};

use super::{BOTH, SIX, cast_card, decide, game, give, open_two, put, to_main};
use crate::facade::chance::Chance;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::{Event, Reason};
use crate::facade::state::Zone;
use crate::facade::{
    Choice, DecisionKind, GameTable, Large, Replay, Scratch, State, TurnStep, apply, next,
};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);

/// "Whenever you visit an Attraction, you gain 10 life. Whenever you roll to visit your Attractions,
/// you gain life equal to the result. Whenever you roll one or more dice, you gain 100 life."
pub(super) static LISTENER: CardDef = card(
    "Test Visit Listener",
    &[FREE.types(Types::ENCHANTMENT).abilities(&[
        Ability::triggered(&Trigger::visits(Players::You)).effect(&gain_life(you(), 10)),
        Ability::triggered(&Trigger::rolls_to_visit(Players::You)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
        Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&gain_life(you(), 100)),
    ])],
);

/// "Roll to visit your Attractions."
pub(super) static ROLLER: CardDef = card(
    "Test Visit Roller",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::roll_to_visit(you()))])],
);

/// "Roll a six-sided die."
pub(super) static D_SIX: CardDef = card(
    "Test D6",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::roll_d(6, &[]))])],
);

/// "I, II, III — You gain 50 life."
pub(super) static SAGA: CardDef = card(
    "Test Saga",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Saga]))
        .abilities(&[Ability::chapters::<1, 3>().effect(&gain_life(you(), 50))])],
);

static VISITED: Amount = Amount::Tally(Players::You, Tally::AttractionsVisited, Span::ThisTurn);

/// "Tap up to X target creatures, where X is the number of Attractions you've visited this turn."
pub(super) static TAPPER: CardDef = card(
    "Test Tapper",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_amount(
            &VISITED,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])],
);

/// A creature for the spell above to target.
pub(super) static TARGET: CardDef = card(
    "Test Target",
    &[FREE.types(Types::CREATURE).power_toughness(1, 1)],
);

fn scripted(rolls: &[u8]) -> Scratch<Large> {
    let mut x = Scratch::recording();
    (x.events).set_chance(Some(Chance::default().with_rolls(rolls)));
    x
}

fn life(s: &State<Large>) -> i64 {
    vellum_kernel::Number::to_i64(s.player(Seat::P0).life())
}

fn visited(t: &GameTable, s: &State<Large>, player: Seat) -> i64 {
    s.tallied(t, Tally::AttractionsVisited, Span::ThisTurn, player)
}

/// Passes from the draw step of `active` to their first priority in the precombat main phase.
fn begin_main(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>, active: Seat) {
    let mut board = s.board();
    board.set_active(active);
    board.set_step(TurnStep::Draw);
    board.set_priority(active);
    while s.turn().step() == TurnStep::Draw {
        decide_with(t, s, x);
        apply(s, t, x, &mut Replay, Choice(0));
    }
}

fn decide_with(
    t: &GameTable,
    s: &mut State<Large>,
    x: &mut Scratch<Large>,
) -> crate::facade::Decision<Large> {
    match next(s, t, x, &mut Replay) {
        crate::facade::Step::Decide(d) => d,
        crate::facade::Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

/// Everything on the stack resolves, with the first answer to each question.
fn settle(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) {
    loop {
        decide_with(t, s, x);
        if s.stack().is_empty() && s.triggers().is_empty() {
            return;
        }
        apply(s, t, x, &mut Replay, Choice(0));
    }
}

/// The results of the dice rolled among the events kept since the last call.
fn rolled(x: &mut Scratch<Large>) -> Vec<i64> {
    (x.events.drain())
        .filter_map(|e| match e {
            Event::DieRolled { result, .. } => Some(result),
            _ => None,
        })
        .collect()
}

/// The first player casts the card named `name` and it resolves, with what it triggers.
fn cast(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>, name: &str) {
    to_main(s);
    let spell = give(t, s, name, Zone::Hand);
    cast_card(t, s, spell);
    settle(t, s, x);
}

/// CR 505.5: only the active player who controls an Attraction rolls, once, and only in their
/// precombat main phase. Each Attraction with that number lit up is visited by that one roll.
#[test]
fn a_precombat_main_phase_rolls_once_and_visits_each_match() {
    for (result, hits) in [(1, 0), (2, 1), (6, 2)] {
        let (t, mut s) = game(&[SIX, BOTH]);
        open_two(&t, &mut s);
        give(&t, &mut s, LISTENER.name, Zone::Battlefield);
        let before = life(&s);
        let mut x = scripted(&[result, 5]);
        begin_main(&t, &mut s, &mut x, Seat::P0);
        settle(&t, &mut s, &mut x);
        assert_eq!(rolled(&mut x), [i64::from(result)]);
        // One trigger for each visit, and one for the roll itself, also when it missed.
        let gained = 10 * hits + i64::from(result) + 100;
        // Each visit also triggers Test Wheel, which gains 1 life.
        let wheel = i64::from(result != 1);
        assert_eq!(life(&s) - before, gained + wheel, "{result}");
        assert_eq!(visited(&t, &s, Seat::P0), hits, "{result}");
    }
}

/// The player whose turn it is controls no Attraction, whatever another player controls.
#[test]
fn nobody_rolls_without_an_attraction_of_their_own() {
    let (t, mut s) = game(&[SIX, BOTH]);
    let mut x = scripted(&[6]);
    begin_main(&t, &mut s, &mut x, Seat::P0);
    assert_eq!(rolled(&mut x), [0; 0], "none was opened");
    open_two(&t, &mut s);
    begin_main(&t, &mut s, &mut x, Seat::P1);
    assert_eq!(rolled(&mut x), [0; 0], "it is the other player's turn");
}

/// CR 703.4f and CR 703.4g: the lore counters come first, then the roll, and what both trigger waits
/// together until a player would get priority.
#[test]
fn a_saga_advances_before_the_roll_and_they_trigger_together() {
    let (t, mut s) = game(&[SIX, BOTH]);
    open_two(&t, &mut s);
    let saga = give(&t, &mut s, SAGA.name, Zone::Battlefield);
    let before = life(&s);
    let mut x = scripted(&[6]);
    begin_main(&t, &mut s, &mut x, Seat::P0);
    assert_eq!(s.counters_of(saga, CounterKind::Lore), 1);
    let order: Vec<&str> = (x.events.drain())
        .filter_map(|e| match e {
            Event::CountersAdded { .. } => Some("lore"),
            Event::DieRolled { .. } => Some("roll"),
            _ => None,
        })
        .collect();
    assert_eq!(order, ["lore", "roll"]);
    assert_eq!(s.triggers().len() + s.stack().len(), 3);
    settle(&t, &mut s, &mut x);
    assert_eq!(life(&s) - before, 51);
}

/// CR 701.52a: an effect makes its player roll even with no Attraction. Another roll of a six-sided
/// die visits nothing and is no roll to visit.
#[test]
fn only_a_roll_to_visit_visits() {
    let (t, mut s) = game(&[SIX, BOTH]);
    give(&t, &mut s, LISTENER.name, Zone::Battlefield);
    let mut x = scripted(&[6, 6, 6]);
    for (name, opened, gained) in [
        (ROLLER.name, false, 106),
        (D_SIX.name, true, 100),
        (ROLLER.name, true, 106 + 20 + 1),
    ] {
        if opened && s.attraction_deck(Seat::P0).len() == 2 {
            open_two(&t, &mut s);
        }
        let before = life(&s);
        cast(&t, &mut s, &mut x, name);
        assert_eq!(life(&s) - before, gained, "{name}, {opened}");
        assert_eq!(rolled(&mut x), [6]);
    }
}

/// An Attraction visited twice triggers twice and counts once. One that has left still counts, and one
/// that left and came back is another object (CR 400.7). The next turn counts from 0.
#[test]
fn visits_trigger_each_time_and_count_each_attraction_once() {
    let (t, mut s) = game(&[SIX, BOTH]);
    open_two(&t, &mut s);
    give(&t, &mut s, LISTENER.name, Zone::Battlefield);
    let mut x = scripted(&[6, 6, 6]);
    let before = life(&s);
    cast(&t, &mut s, &mut x, ROLLER.name);
    cast(&t, &mut s, &mut x, ROLLER.name);
    assert_eq!(life(&s) - before, 2 * (100 + 6 + 20 + 1));
    assert_eq!(visited(&t, &s, Seat::P0), 2);
    let attractions: Vec<_> = (s.battlefield().iter().copied())
        .filter(|&slot| s.is_attraction_card(slot))
        .collect();
    put(&t, &mut s, attractions[0], Zone::Graveyard, Reason::Destroy);
    assert_eq!(visited(&t, &s, Seat::P0), 2, "one left");
    put(&t, &mut s, attractions[1], Zone::Exile, Reason::Effect);
    put(
        &t,
        &mut s,
        attractions[1],
        Zone::Battlefield,
        Reason::Effect,
    );
    cast(&t, &mut s, &mut x, ROLLER.name);
    assert_eq!(visited(&t, &s, Seat::P0), 3, "one is a new object");
    assert_eq!(visited(&t, &s, Seat::P1), 0);
    s.check_invariants(&t).unwrap();
    let turn = s.turn().number();
    while s.turn().number() == turn {
        decide_with(&t, &mut s, &mut x);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    assert_eq!(visited(&t, &s, Seat::P0), 0);
}

/// CR 601.2c: the count is read as the spell is cast.
#[test]
fn a_target_cap_reads_the_attractions_visited() {
    for (rolls, most) in [(&[1][..], 0), (&[2], 1), (&[6, 6], 2)] {
        let (t, mut s) = game(&[SIX, BOTH]);
        open_two(&t, &mut s);
        for _ in 0..3 {
            give(&t, &mut s, TARGET.name, Zone::Battlefield);
        }
        let mut x = scripted(rolls);
        for _ in rolls {
            cast(&t, &mut s, &mut x, ROLLER.name);
        }
        to_main(&mut s);
        let spell = give(&t, &mut s, TAPPER.name, Zone::Hand);
        cast_card(&t, &mut s, spell);
        loop {
            let d = decide(&t, &mut s);
            let pick = match d.kind {
                // It resolves at once where nobody can answer it.
                DecisionKind::Priority if s.stack().is_empty() => break,
                // The greatest number is offered last.
                DecisionKind::TargetCount => Choice::at(d.len() - 1),
                _ => Choice(0),
            };
            apply(&mut s, &t, &mut Scratch::new(), &mut Replay, pick);
        }
        let chosen = (s.battlefield().iter())
            .filter(|&&slot| s.object(slot).is_tapped())
            .count();
        assert_eq!(chosen, most, "{rolls:?}");
    }
}
