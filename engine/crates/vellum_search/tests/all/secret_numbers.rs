//! A number a player chose in secret ([`ChoiceEffect::asks_secret_numbers`]), as Menacing
//! Ogre asks for, stays out of a state dealt for the player who chooses after them.

use std::collections::BTreeSet;

use vellum_engine::card::{
    Ability, CardDef, CardShape, ChoiceEffect, Effect, Face, Players, Types,
};
use vellum_engine::event::Sink;
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::Pending;
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, DecisionKind, Decklist, Format, GameTable, Observation, Opt, Profile,
    Replay, Scratch, Seat, Slot, State, Step, Zone, ZoneKey, apply, next,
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
fn dealt(s: &State, t: &GameTable, viewer: Seat) -> BTreeSet<Vec<usize>> {
    (0..20)
        .map(|seed| {
            let state = Observation::new(s, viewer).determinize(t, &mut SplitMix64::new(seed));
            let Pending::Resolving(paused) = state.pending() else {
                panic!("the resolution waits");
            };
            paused.record.iter().map(|&n| usize::from(n)).collect()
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
