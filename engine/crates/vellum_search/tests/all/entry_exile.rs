//! The rollout policy's answers to "As Mimeoplasm enters, exile up to X creature cards from your
//! graveyard. It enters with three +1/+1 counters on it for each": it exiles as many as it may.
//! And to "As Indominus Rex enters, discard any number of creature cards", for a counter of each
//! keyword they have: only cards that add a keyword.

use vellum_engine::card::{
    Ability, CardDef, CardShape, Face, Filter, Purpose, Replacement, Subtype, Subtypes, Types, mana,
};
use vellum_engine::event::Sink;
use vellum_engine::state::CounterKind;
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, DecisionKind, Decklist, Format, GameTable, Opt, Profile, Replay, Scratch,
    Seat, Slot, State, Step, UnsignedNumber as _, Zone, ZoneKey, apply, next, observe,
};
use vellum_search::RolloutPolicy;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
};
static CREATURE: Filter = Filter::Types(Types::CREATURE);
static OOZE: CardDef = CardDef {
    name: "Test Ooze",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(mana::mana("{X}"))
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .abilities(&[Ability::replacing(&Replacement::exile_up_to_x_as_enters(
            3, &CREATURE,
        ))])],
};
static GROVE: CardDef = CardDef {
    name: "Test Grove",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
};
static CARDS: CardTable = CardTable::new(&[&BEAR, &OOZE, &GROVE]);
const DECK: &Decklist = &[(4, "Test Bear"), (1, "Test Ooze"), (35, "Test Grove")];

/// Moves `count` cards named `name` from `me`'s hand and library to `to`.
fn put(t: &GameTable, s: &mut State, me: Seat, name: &str, count: usize, to: Zone) {
    let from = s.zone(ZoneKey::Of(me, Zone::Hand)) | s.zone(ZoneKey::Of(me, Zone::Library));
    let cards: Vec<Slot> = Slot::all()
        .filter(|&slot| from.contains(slot) && s.definition_name(t, slot) == name)
        .take(count)
        .collect();
    assert_eq!(cards.len(), count, "{name}");
    for card in cards {
        s.move_object(&mut Sink::off(), card, to, Place::Top)
            .unwrap();
    }
}

#[test]
fn a_rollout_exiles_as_many_cards_as_it_may_as_a_permanent_enters() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    let mut started = false;
    let mut cast = false;
    let mut exiled = 0;
    for _ in 0..200 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let find = |wanted: &dyn Fn(Opt) -> bool| {
            (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        if d.kind == DecisionKind::Priority && !started {
            started = true;
            put(&t, &mut s, d.player, BEAR.name, 3, Zone::Graveyard);
            put(&t, &mut s, d.player, GROVE.name, 2, Zone::Battlefield);
            put(&t, &mut s, d.player, OOZE.name, 1, Zone::Hand);
            continue;
        }
        let choice = if d.prompt.purpose == Purpose::ExileCost {
            exiled += 1;
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else if d.kind == DecisionKind::X {
            find(&|option| matches!(option, Opt::Number(n) if n.to_u64() == 2)).unwrap()
        } else if d.kind == DecisionKind::Priority && !cast {
            cast = true;
            find(&|option| {
                matches!(option, Opt::Cast { slot, .. }
                    if s.definition_name(&t, slot) == OOZE.name)
            })
            .expect("the ooze is castable")
        } else if exiled > 0 {
            break;
        } else {
            find(&|option| option == Opt::Keep).unwrap_or(Choice(0))
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert_eq!(exiled, 2, "X is 2, of three creature cards");
    let ooze = (s.battlefield().iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == OOZE.name)
        .expect("it lived");
    assert_eq!(u32::from(s.counters_of(ooze, CounterKind::PlusOne)), 6);
}

/// Zetalpa has five of the keywords and Aerial Responder adds lifelink. A second Responder and a
/// creature with no keyword would add nothing.
#[test]
fn a_rollout_discards_only_cards_that_add_a_keyword_counter() {
    use vellum_cards::names::{
        AERIAL_RESPONDER, FOREST, GRIZZLY_BEARS, INDOMINUS_REX_ALPHA, SWAMP, ZETALPA_PRIMAL_DAWN,
    };
    use vellum_scenario::{Action, Live, P0, P1, Scenario};
    const SCENARIO: Scenario = Scenario::new("discarding for keyword counters")
        .battlefield(P0, &[SWAMP, SWAMP, FOREST, FOREST, FOREST])
        .hand(
            P0,
            &[
                INDOMINUS_REX_ALPHA,
                AERIAL_RESPONDER,
                AERIAL_RESPONDER,
                GRIZZLY_BEARS,
                ZETALPA_PRIMAL_DAWN,
            ],
        )
        .library(P0, &[SWAMP; 8])
        .library(P1, &[SWAMP; 8]);
    let mut live = Live::new(&vellum_cards::CARDS, &SCENARIO).unwrap();
    live.position(Action::pass(P0)).unwrap();
    let t = live.table();
    let policy = RolloutPolicy::new(t);
    let mut s = *live.state();
    let mut x = Scratch::new();
    let mut discarded = Vec::new();
    for _ in 0..200 {
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let option = |wanted: &dyn Fn(Opt) -> bool| {
            (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        let choice = if d.prompt.purpose == Purpose::Discard {
            let choice = policy.choose(t, observe(&s, t, &mut x, d.decider), &d);
            let Some(Opt::Object(slot)) = d.candidates.option(choice) else {
                assert_eq!(discarded, [ZETALPA_PRIMAL_DAWN, AERIAL_RESPONDER]);
                return;
            };
            discarded.push(s.definition_name(t, slot));
            choice
        } else {
            option(&|o| {
                matches!(o, Opt::Cast { slot, .. }
                    if s.definition_name(t, slot) == INDOMINUS_REX_ALPHA)
            })
            .or_else(|| option(&|o| o == Opt::Pass))
            .unwrap_or(Choice(0))
        };
        apply(&mut s, t, &mut x, &mut Replay, choice);
    }
    panic!("Indominus Rex never entered");
}
