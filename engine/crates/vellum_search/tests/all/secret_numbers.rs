//! A number a player chose in secret ([`ChoiceEffect::asks_secret_numbers`]), as Menacing
//! Ogre asks for, stays out of a state dealt for the player who chooses after them.

use std::collections::BTreeSet;

use vellum_engine::card::{
    Ability, CardDef, CardShape, ChoiceEffect, Effect, Face, Players, Purpose, Types,
};
use vellum_engine::event::Sink;
use vellum_engine::layout::Queue as _;
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::Pending;
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, DecisionKind, Decklist, Format, GameTable, Large, Layout, Observation, Opt,
    Profile, Replay, Scratch, Seat, Slot, Small, State, Step, Zone, ZoneKey, apply, next,
};

use crate::Other as _;

/// A sorcery with no cost and this effect.
const fn sorcery(faces: &'static [Face]) -> CardDef {
    CardDef {
        name: "Test Bidding",
        shape: CardShape::Single,
        tokens: &[],
        faces,
    }
}

const BLANK: Face = Face::EMPTY
    .cost(vellum_engine::card::ManaCost::NONE)
    .types(Types::SORCERY);

/// "Each player secretly chooses a number ..."
static BIDDING: CardDef = sorcery(&[BLANK.abilities(&[Ability::spell().effect(&Effect::Choice(
    ChoiceEffect::EachPlayerSecretlyChoosesNumber,
))])]);

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers ...
/// Each player may draw up to three cards", which asks each of them for another number.
static REVEALING: CardDef =
    sorcery(&[
        BLANK.abilities(&[Ability::spell().effect(&Effect::Sequence(&[
            Effect::Choice(ChoiceEffect::EachPlayerRevealsSecretNumber),
            Effect::DrawUpTo {
                player: Players::EachPlayer,
                max: 3,
            },
        ]))]),
    ]);

static LAND: CardDef = CardDef {
    name: "Test Bidding Land",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY.types(Types::LAND)],
};

static CARDS: CardTable = CardTable::new(&[&BIDDING, &LAND]);
static REVEALING_CARDS: CardTable = CardTable::new(&[&REVEALING, &LAND]);
const DECK: &Decklist = &[(4, BIDDING.name), (16, LAND.name)];

/// The number the first player chooses.
const CHOSEN: u16 = 7;

/// The game as the second player is asked for a number, and the first player.
fn second_question(t: &GameTable, x: &mut Scratch) -> (State, Seat) {
    let mut s = State::new(t, 3, Profile::EXACT).unwrap();
    let mut cast = None;
    for _ in 0..60 {
        let Step::Decide(d) = next(&mut s, t, x, &mut Replay) else {
            panic!("the game ended");
        };
        if let Some((slot, me)) = cast {
            let asks = d.kind == DecisionKind::Mode;
            if asks && d.player != me {
                return (s, me);
            }
            let casts = |c: Choice| matches!(d.candidates.option(c), Some(Opt::Cast { slot: at, .. }) if at == slot);
            let choice = (0..d.len()).map(Choice::at).find(|&c| casts(c));
            let otherwise = Choice(if asks { CHOSEN } else { 0 });
            apply(&mut s, t, x, &mut Replay, choice.unwrap_or(otherwise));
            continue;
        }
        if d.kind == DecisionKind::Priority {
            let me = d.player;
            let library = s.zone(ZoneKey::Of(me, Zone::Library));
            let hand = s.zone(ZoneKey::Of(me, Zone::Hand));
            let slot = Slot::all()
                .filter(|&slot| library.contains(slot) || hand.contains(slot))
                .find(|&slot| s.definition_name(t, slot) == BIDDING.name)
                .unwrap();
            if library.contains(slot) {
                s.move_object(&mut Sink::off(), slot, Zone::Hand, Place::Top)
                    .unwrap();
            }
            cast = Some((slot, me));
            continue;
        }
        let keep = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(Opt::Keep));
        apply(&mut s, t, x, &mut Replay, keep.unwrap_or(Choice(0)));
    }
    panic!("the second player was never asked");
}

/// The answers recorded in a state dealt for `viewer` with each of several seeds.
fn dealt<L: Layout>(s: &State<L>, t: &GameTable, viewer: Seat) -> BTreeSet<Vec<usize>> {
    (0..20)
        .map(|seed| {
            let state = Observation::new(s, viewer).determinize(t, &mut SplitMix64::new(seed));
            let Pending::Resolving(paused) = state.pending() else {
                panic!("the resolution waits");
            };
            paused.record.iter().map(|&n| n.into()).collect()
        })
        .collect()
}

#[test]
fn a_number_chosen_in_secret_is_dealt_anew_for_the_next_player() {
    for cards in [&CARDS, &REVEALING_CARDS] {
        let t = GameTable::new(Format::CONSTRUCTED, cards, [DECK; 2]).unwrap();
        let (s, me) = second_question(&t, &mut Scratch::new());
        let own = BTreeSet::from([vec![usize::from(CHOSEN)]]);
        assert_eq!(dealt(&s, &t, me), own, "the player who chose it knows it");
        let theirs = dealt(&s, &t, me.other());
        assert!(theirs.len() > 3, "the other player's is drawn: {theirs:?}");
    }
}

/// Every number is revealed by the time a later instruction asks for one, so none is drawn anew.
#[test]
fn numbers_already_revealed_are_dealt_as_they_are() {
    let t = GameTable::new(Format::CONSTRUCTED, &REVEALING_CARDS, [DECK; 2]).unwrap();
    let x = &mut Scratch::new();
    let (mut s, me) = second_question(&t, x);
    let mut known = vec![usize::from(CHOSEN)];
    for (answer, drawer) in [(3, me), (1, me.other())] {
        apply(&mut s, &t, x, &mut Replay, Choice(answer));
        known.push(usize::from(answer));
        let Step::Decide(d) = next(&mut s, &t, x, &mut Replay) else {
            panic!("the game ended");
        };
        assert_eq!((d.kind, d.player), (DecisionKind::Mode, drawer));
        for viewer in [me, me.other()] {
            let dealt = dealt(&s, &t, viewer);
            assert_eq!(dealt, BTreeSet::from([known.clone()]));
        }
    }
}

/// The Toymaker's Trap on its controller's upkeep in a game of `seats`, answered until `stop` says
/// so: each question for a number is answered with its third option, and any other with its first.
fn trap_until<L: Layout>(
    seats: u8,
    stop: impl Fn(&vellum_engine::Decision<L>) -> bool,
) -> (GameTable, State<L>, vellum_engine::Decision<L>) {
    use vellum_cards::names;
    use vellum_scenario::{P0, Scenario};
    // The turn before the controller's next upkeep.
    let turn = u16::from(seats);
    let last = vellum_engine::Seat::new(seats - 1);
    let scenario = Scenario::new("a number chosen in secret")
        .seats(seats)
        .at(turn, last, vellum_engine::TurnStep::PostcombatMain)
        .battlefield(P0, &[names::THE_TOYMAKERS_TRAP])
        .library(P0, &[names::SWAMP; 6]);
    let (t, mut s) = vellum_scenario::position_in(&vellum_cards::CARDS, &scenario).unwrap();
    let mut x = Scratch::<L>::new();
    for _ in 0..60 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if stop(&d) {
            return (t, s, d);
        }
        let number = d.prompt.purpose == Purpose::ChooseNumber;
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            Choice(if number { 2 } else { 0 }),
        );
    }
    panic!("the question was never asked");
}

/// An opponent who guesses the number, or who watches another opponent be chosen to guess it, can
/// be dealt every number that is left, and its chooser is dealt the one they chose.
#[test]
fn a_number_to_guess_is_dealt_anew_for_every_opponent() {
    let guess = |d: &vellum_engine::Decision| {
        d.prompt.purpose == Purpose::ChooseNumber && d.prompt.most == 1
    };
    let (t, s, d) = trap_until::<Small>(2, guess);
    assert_eq!(d.len(), 5, "no number was used before");
    let me = d.player.other();
    assert_eq!(dealt(&s, &t, me), BTreeSet::from([vec![2]]));
    let theirs = dealt(&s, &t, d.player);
    assert_eq!(theirs, (0..5).map(|n| vec![n]).collect());

    // The controller is asked who guesses, and a third player learns nothing either.
    let whom = |d: &vellum_engine::Decision<Large>| d.prompt.purpose == Purpose::Choose;
    let (t, s, d) = trap_until::<Large>(3, whom);
    let me = d.player;
    assert_eq!(dealt(&s, &t, me), BTreeSet::from([vec![2]]));
    for viewer in s.opponents_of(me).in_seat_order() {
        assert_eq!(dealt(&s, &t, viewer), (0..5).map(|n| vec![n]).collect());
    }
}
