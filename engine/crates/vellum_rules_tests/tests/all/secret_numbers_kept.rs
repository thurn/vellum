//! Numbers hidden in secret by each player and then revealed (`ChoiceEffect::SecretNumbersKept`):
//! what each seat is dealt while the choices are open, and that the same answers play out the same.

use std::collections::BTreeSet;

use vellum_card::prelude::*;
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;
use vellum_kernel::state::Pending;

use crate::facade::card::{CardDef, Face};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::rng::SplitMix64;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Observation, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};

/// "Each player hides at least one item, then all players reveal them simultaneously. ..."
static HIDING: CardDef = card(
    "Test Hiding",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::SecretNumbersKept {
                players: Players::EachPlayer,
                least: 1,
            })),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&HIDING]);

const SEATS: [Seat; 3] = [Seat::P0, Seat::P1, Seat::P2];

/// The options the three players take, in turn order. The first option is one item.
const ANSWERS: [u16; 3] = [6, 2, 2];

/// A three-player game in which the first player has cast the spell, as the first number is asked.
fn first_question() -> (GameTable, State<Large>, Scratch<Large>) {
    let deck: &[(u8, &str)] = &[(20, "Test Hiding")];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &CARDS,
        &[deck; 3],
        &[&[] as &[(u8, &str)]; 3],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(Seat::P0, Zone::Library))).next())
        .expect("a card");
    event::move_one(
        &mut s,
        &t,
        &mut Sink::off(),
        slot,
        Zone::Hand,
        Reason::Effect,
    )
    .unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    let mut x = Scratch::<Large>::new();
    for _ in 0..20 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::Mode {
            return (t, s, x);
        }
        // The spell where it can be cast, and otherwise the first option, which passes.
        let cast = (0..d.len())
            .map(Choice::at)
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })));
        apply(&mut s, &t, &mut x, &mut Replay, cast.unwrap_or(Choice(0)));
    }
    panic!("no number was asked for");
}

/// Answers the open question, which must be `player`'s.
fn answer(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>, player: Seat, place: u16) {
    let Step::Decide(d) = next(s, t, x, &mut Replay) else {
        panic!("the game ended");
    };
    assert_eq!((d.kind, d.player), (DecisionKind::Mode, player));
    apply(s, t, x, &mut Replay, Choice(place));
}

/// The life totals once the spell has resolved.
fn lives(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> [i64; 3] {
    next(s, t, x, &mut Replay);
    SEATS.map(|seat| s.player(seat).life().to_i64())
}

/// The answers recorded in states dealt for `viewer` with each of several seeds.
fn dealt(t: &GameTable, s: &State<Large>, viewer: Seat) -> Vec<BTreeSet<usize>> {
    let mut seen: Vec<BTreeSet<usize>> = Vec::new();
    for seed in 0..40 {
        let world = Observation::new(s, viewer).determinize(t, &mut SplitMix64::new(seed));
        let Pending::Resolving(paused) = world.pending() else {
            panic!("the resolution waits");
        };
        seen.resize_with(paused.record.len(), BTreeSet::new);
        for (seen, &answer) in seen.iter_mut().zip(paused.record.as_slice()) {
            seen.insert(usize::from(answer));
        }
    }
    seen
}

#[test]
fn no_seat_is_dealt_another_players_hidden_number() {
    let (t, mut s, mut x) = first_question();
    answer(&t, &mut s, &mut x, Seat::P0, ANSWERS[0]);
    answer(&t, &mut s, &mut x, Seat::P1, ANSWERS[1]);
    for viewer in SEATS {
        let seen = dealt(&t, &s, viewer);
        assert_eq!(seen.len(), 2);
        for ((chooser, place), seen) in SEATS.into_iter().zip(ANSWERS).zip(seen) {
            if chooser == viewer {
                assert_eq!(seen, BTreeSet::from([usize::from(place)]));
            } else {
                assert!(seen.len() > 3, "{viewer:?} is dealt {seen:?}");
            }
        }
    }
}

#[test]
fn the_same_answers_play_out_the_same() {
    let play = || {
        let (t, mut s, mut x) = first_question();
        for (player, place) in SEATS.into_iter().zip(ANSWERS) {
            answer(&t, &mut s, &mut x, player, place);
        }
        lives(&t, &mut s, &mut x)
    };
    // Seven, three and three items: those with three then lose half of 17, rounded up.
    assert_eq!(play(), [13, 8, 8]);
    assert_eq!(play(), play());

    // A copy of the state taken while a number is pending goes on to the same totals: what was
    // answered is replayed from the state, not from the scratch space that answered it.
    let (t, mut s, mut x) = first_question();
    answer(&t, &mut s, &mut x, Seat::P0, ANSWERS[0]);
    answer(&t, &mut s, &mut x, Seat::P1, ANSWERS[1]);
    let mut saved = s.clone();
    answer(&t, &mut s, &mut x, Seat::P2, ANSWERS[2]);
    answer(&t, &mut saved, &mut Scratch::new(), Seat::P2, ANSWERS[2]);
    assert_eq!(
        lives(&t, &mut saved, &mut Scratch::new()),
        lives(&t, &mut s, &mut x)
    );
}
