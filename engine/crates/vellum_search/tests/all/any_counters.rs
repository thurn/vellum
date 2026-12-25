//! The rollout policy's answer to which kind of counter to remove
//! (`Purpose::RemoveCounterKind`): an opponent's helping counters and the decider's own hurting
//! counters go first, and an "up to" removal stops once only counters the decider would rather
//! leave are left. It reads only the counters on the permanent, which every player sees.

use vellum_engine::card::{CardDef, CardShape, Face, Prompt, Purpose, Types};
use vellum_engine::event::Sink;
use vellum_engine::state::CounterKind;
use vellum_engine::zone::Place;
use vellum_engine::{
    Bitboard, CardTable, Choice, Decision, DecisionKind, Decklist, Format, GameTable, OPTIONS, Opt,
    Profile, Scratch, Seat, Slot, Small, State, Zone, ZoneKey, observe,
};
use vellum_search::RolloutPolicy;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
};

static CARDS: CardTable = CardTable::new(&[&BEAR]);
const DECK: &Decklist = &[(40, "Test Bear")];

/// A bear of `player`'s on the battlefield with the counters `held`.
fn bear(t: &GameTable, s: &mut State, player: Seat, held: &[(CounterKind, u8)]) -> Slot {
    let library = s.zone(ZoneKey::Of(player, Zone::Library));
    let slot = Slot::all()
        .find(|&slot| library.contains(slot) && s.definition_name(t, slot) == BEAR.name)
        .unwrap();
    s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    for &(kind, n) in held {
        let object = s.current(s.object_ref(slot)).unwrap();
        let _added = s.add_counters(object, kind, n, false).unwrap();
    }
    vellum_engine::rederive(s, t).unwrap();
    slot
}

/// The question about the bear in `slot`: its kinds in `CounterKind::ALL` order, and Done for
/// an "up to" removal.
fn question(player: Seat, slot: Slot, kinds: &[CounterKind], up_to: bool) -> Decision {
    let mut list = <Small as vellum_engine::Layout>::Queue::<Opt, OPTIONS>::default();
    let mut sorted = kinds.to_vec();
    sorted.sort_by_key(|&kind| kind as u8);
    for kind in sorted {
        list.push(Opt::Number(kind as u8)).unwrap();
    }
    if up_to {
        list.push(Opt::Done).unwrap();
    }
    Decision::options(
        player,
        DecisionKind::Mode,
        list,
        Prompt::new(Purpose::RemoveCounterKind),
    )
    .about(Bitboard::single(slot))
}

fn answer(t: &GameTable, s: &State, d: &Decision) -> Option<Opt> {
    let mut x = Scratch::new();
    let policy = RolloutPolicy::new(t);
    let c: Choice = policy.choose(t, observe(s, t, &mut x, d.decider), d);
    d.candidates.option(c)
}

#[test]
fn a_rollout_removes_helping_counters_from_an_opponents_creature_first() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let held = [(CounterKind::PlusOne, 1), (CounterKind::Stun, 1)];
    let theirs = bear(&t, &mut s, Seat::P1, &held);
    let d = question(
        Seat::P0,
        theirs,
        &[CounterKind::PlusOne, CounterKind::Stun],
        true,
    );
    assert_eq!(
        answer(&t, &s, &d),
        Some(Opt::Number(CounterKind::PlusOne as u8))
    );
    // With only its stun counter left, it stops.
    let d = question(Seat::P0, theirs, &[CounterKind::Stun], true);
    assert_eq!(answer(&t, &s, &d), Some(Opt::Done));
}

#[test]
fn a_rollout_removes_hurting_counters_from_its_own_creature_first() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let held = [(CounterKind::MinusOne, 1), (CounterKind::Flying, 1)];
    let mine = bear(&t, &mut s, Seat::P0, &held);
    let kinds = [CounterKind::MinusOne, CounterKind::Flying];
    let d = question(Seat::P0, mine, &kinds, false);
    assert_eq!(
        answer(&t, &s, &d),
        Some(Opt::Number(CounterKind::MinusOne as u8))
    );
}

/// The same choice about a player's counters: an opponent loses energy and keeps their poison,
/// and the decider removes their own poison.
#[test]
fn a_rollout_leaves_an_opponent_their_poison_and_takes_their_energy() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let s = State::new(&t, 1, Profile::EXACT).unwrap();
    let about = |player, kinds: &[CounterKind]| {
        let mut list = <Small as vellum_engine::Layout>::Queue::<Opt, OPTIONS>::default();
        for &kind in kinds {
            list.push(Opt::Number(kind as u8)).unwrap();
        }
        list.push(Opt::Done).unwrap();
        let prompt = Prompt::remove_counter_of(player);
        Decision::options(Seat::P0, DecisionKind::Mode, list, prompt)
    };
    let (energy, poison) = (CounterKind::Energy, CounterKind::Poison);
    let answer = |d: Decision| answer(&t, &s, &d);
    let d = about(Seat::P1, &[energy, poison]);
    assert_eq!(answer(d), Some(Opt::Number(energy as u8)));
    assert_eq!(answer(about(Seat::P1, &[poison])), Some(Opt::Done));
    let d = about(Seat::P0, &[energy, poison]);
    assert_eq!(answer(d), Some(Opt::Number(poison as u8)));
}

/// A counter that is moved ends up on another permanent, so nothing is gained by moving more of
/// them than the one an instruction to move "one or more" requires.
#[test]
fn a_rollout_moves_one_counter_and_stops() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let mine = bear(&t, &mut s, Seat::P0, &[(CounterKind::MinusOne, 1)]);
    let mut d = question(Seat::P0, mine, &[CounterKind::MinusOne], true);
    d.prompt = Prompt::move_counter_kind();
    assert_eq!(answer(&t, &s, &d), Some(Opt::Done));
}
