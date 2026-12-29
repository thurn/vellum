//! Copying a printed card that left a graveyard ([`vellum_card::ChoiceEffect::MayCopyCardThatLeft`]):
//! moving to hand, exile, battlefield, stack, or shuffled into a library; mixed batches with a
//! land; batches with no artifact or creature card; source leaving in response; two copies of the
//! permanent; both seats and three players; and the copy ending at end of turn while the counter
//! stays.

use vellum_card::effect::build::{add_counters, may_copy_card_that_left, sequence, this};
use vellum_card::{CounterKind, Duration, Filter, Players, Trigger, Types};
use vellum_kernel::format::Format;
use vellum_kernel::table::Capability;

use super::begin;
use super::events::find;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face};
use crate::facade::continuous::layers;
use crate::facade::ids::Seat;
use crate::facade::layout::{Large, Layout, Small};
use crate::facade::replacement::event::{self, Entry, Reason, Sink};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, ConcreteLayout, Decision, DecisionKind, Decklist, GameTable, Opt, Profile,
    Replay, Scratch, State, Step, apply, next,
};

static LAND: CardDef = CardDef {
    name: "Test Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static RELIC: CardDef = CardDef {
    name: "Test Relic",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then
/// you may have this creature become a copy of an artifact or creature card from among those cards
/// until end of turn."
static COPIER: CardDef = CardDef {
    name: "Test Copier",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            may_copy_card_that_left(
                this(),
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Duration::EndOfTurn,
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static GRAVE_CAST: CardDef = CardDef {
    name: "Test Grave Cast",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::cast_from_graveyard_each_turn(&Filter::Any)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &RELIC, &COPIER, &GRAVE_CAST]);

const DECK: &Decklist = &[
    (4, "Test Copier"),
    (4, "Test Bear"),
    (4, "Test Relic"),
    (2, "Test Grave Cast"),
    (26, "Test Land"),
];

const NO_COPIER_DECK: &Decklist = &[(4, "Test Bear"), (4, "Test Relic"), (32, "Test Land")];

fn game_two() -> (GameTable, State<Small>, Seat, Scratch<Small>) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    (t, s, p, Scratch::new())
}

fn game_three() -> (GameTable, State<Large>, Scratch<Large>) {
    let decks = vec![DECK; 3];
    let sideboards: Vec<&Decklist> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    loop {
        let Step::Decide(_) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended before precombat main");
        };
        if s.turn().step() == TurnStep::PrecombatMain {
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    (t, s, x)
}

fn card_in<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    player: Seat,
    name: &str,
    zone: Zone,
) -> L::Slot {
    let slot = find(s, t, player, name);
    s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
    slot
}

fn put<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, name: &str) -> L::Slot {
    card_in(t, s, player, name, Zone::Battlefield)
}

/// Steps until the next non-priority decision (or priority after the stack empties).
/// Passes priority and orders triggers automatically.
fn step_to_choice<L: ConcreteLayout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
) -> Option<Decision<L>> {
    for _ in 0..64 {
        let Step::Decide(d) = next(s, t, x, &mut Replay) else {
            return None;
        };
        match d.kind {
            DecisionKind::Priority => {
                if s.stack().is_empty() && s.triggers().is_empty() {
                    return None;
                }
                let pass = (0..d.len())
                    .find(|&i| d.candidates.option(Choice(i as u16)) == Some(Opt::Pass))
                    .unwrap();
                apply(s, t, x, &mut Replay, Choice(pass as u16));
            }
            DecisionKind::TriggerOrder => {
                apply(s, t, x, &mut Replay, Choice(0));
            }
            _ => return Some(d),
        }
    }
    panic!("stuck stepping to choice");
}

/// Advances through priority passes until the next turn's precombat main phase.
fn advance_to_next_turn<L: ConcreteLayout>(t: &GameTable, s: &mut State<L>, x: &mut Scratch<L>) {
    let start_turn = s.turn().number();
    for _ in 0..256 {
        let Step::Decide(d) = next(s, t, x, &mut Replay) else {
            break;
        };
        if s.turn().number() > start_turn && s.turn().step() == TurnStep::PrecombatMain {
            return;
        }
        let c = match d.kind {
            DecisionKind::Priority => (0..d.len())
                .find(|&i| d.candidates.option(Choice(i as u16)) == Some(Opt::Pass))
                .map_or(Choice(0), |i| Choice(i as u16)),
            _ => Choice(0),
        };
        apply(s, t, x, &mut Replay, c);
    }
    assert!(
        s.turn().number() > start_turn,
        "expected turn to advance past cleanup"
    );
}

#[test]
fn games_without_the_mechanic_do_not_enable_the_capability() {
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [NO_COPIER_DECK, NO_COPIER_DECK],
    )
    .unwrap();
    assert!(!t.can(Capability::CarriesCardsThatLeftGraveyard));
    let t_with = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    assert!(t_with.can(Capability::CarriesCardsThatLeftGraveyard));
}

#[test]
fn copies_card_leaving_to_each_destination_zone_and_ends_at_eot() {
    for (dest, reason, shuffle) in [
        (Zone::Hand, Reason::Effect, false),
        (Zone::Exile, Reason::Exile, false),
        (Zone::Battlefield, Reason::Effect, false),
        (Zone::Library, Reason::Effect, true),
    ] {
        let (t, mut s, p, mut x) = game_two();
        let copier = put(&mut s, &t, p, "Test Copier");
        let bear = card_in(&t, &mut s, p, "Test Bear", Zone::Graveyard);
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

        event::move_one(&mut s, &t, &mut x.events, bear, dest, reason).unwrap();
        if shuffle {
            // Rebinds card identities at random among library slots before resolution.
            s.shuffle_library(p).unwrap();
        }
        assert_eq!(s.triggers().len(), 1, "dest={dest:?}");

        let d = step_to_choice(&t, &mut s, &mut x).expect("expected copy choice");
        assert_eq!(d.player, p);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        assert_eq!(d.len(), 2, "one card + decline for dest={dest:?}");
        // Choose the Bear (option 0 is Opt::Number(1)).
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        assert!(step_to_choice(&t, &mut s, &mut x).is_none());

        assert_eq!(s.name(&t, copier), "Test Bear", "dest={dest:?}");
        assert_eq!(
            s.counters(copier).get(CounterKind::PlusOne),
            1,
            "dest={dest:?}"
        );
        assert_eq!(s.power(&t, copier), 5, "4/5 Bear + +1/+1 counter");
        assert_eq!(s.toughness(&t, copier), 6);

        // At end of turn, copy ends and +1/+1 counter stays.
        advance_to_next_turn(&t, &mut s, &mut x);
        assert_eq!(
            s.name(&t, copier),
            "Test Copier",
            "copy ended for dest={dest:?}"
        );
        assert_eq!(s.counters(copier).get(CounterKind::PlusOne), 1);
        assert_eq!(s.power(&t, copier), 3, "2/2 Copier + +1/+1 counter");
        assert_eq!(s.toughness(&t, copier), 3);
    }

    // Leaving the graveyard onto the stack by casting from the graveyard.
    {
        let (t, mut s, p, mut x) = game_two();
        let copier = put(&mut s, &t, p, "Test Copier");
        let _enabler = put(&mut s, &t, p, "Test Grave Cast");
        let bear = card_in(&t, &mut s, p, "Test Bear", Zone::Graveyard);
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

        let Step::Decide(priority) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("expected priority");
        };
        let cast = (0..priority.len())
            .find(|&i| {
                matches!(
                    priority.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == bear
                )
            })
            .expect("expected to cast Test Bear from graveyard");
        apply(&mut s, &t, &mut x, &mut Replay, Choice(cast as u16));

        let d = step_to_choice(&t, &mut s, &mut x).expect("expected copy choice on cast");
        assert_eq!(d.player, p);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        assert_eq!(d.len(), 2);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        assert!(step_to_choice(&t, &mut s, &mut x).is_none());

        assert_eq!(s.name(&t, copier), "Test Bear");
        assert_eq!(s.counters(copier).get(CounterKind::PlusOne), 1);
        assert_eq!(s.power(&t, copier), 5);
    }
}

#[test]
fn two_cards_leave_together_one_a_land_triggers_once_and_offers_only_creature() {
    let (t, mut s, p, mut x) = game_two();
    let copier = put(&mut s, &t, p, "Test Copier");
    let land = card_in(&t, &mut s, p, "Test Land", Zone::Graveyard);
    let bear = card_in(&t, &mut s, p, "Test Bear", Zone::Graveyard);
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    let mut both = Bitboard::single(land);
    both.insert(bear);
    event::move_batch(
        &mut s,
        &t,
        &mut x.events,
        both,
        Zone::Exile,
        Reason::Exile,
        Entry::default(),
    )
    .unwrap();
    assert_eq!(s.triggers().len(), 1, "batched trigger fires once");

    let d = step_to_choice(&t, &mut s, &mut x).expect("expected copy choice");
    assert_eq!(d.len(), 2, "only Test Bear + Decline (not Test Land)");
    apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    assert!(step_to_choice(&t, &mut s, &mut x).is_none());

    assert_eq!(s.name(&t, copier), "Test Bear");
    assert_eq!(s.counters(copier).get(CounterKind::PlusOne), 1);
}

#[test]
fn only_land_leaves_puts_counter_and_skips_copy_prompt() {
    let (t, mut s, p, mut x) = game_two();
    let copier = put(&mut s, &t, p, "Test Copier");
    let land = card_in(&t, &mut s, p, "Test Land", Zone::Graveyard);
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    event::move_one(&mut s, &t, &mut x.events, land, Zone::Exile, Reason::Exile).unwrap();
    assert_eq!(s.triggers().len(), 1);

    // No copy prompt is offered, yet the +1/+1 counter is still put on the creature.
    assert!(step_to_choice(&t, &mut s, &mut x).is_none());
    assert_eq!(s.name(&t, copier), "Test Copier");
    assert_eq!(s.counters(copier).get(CounterKind::PlusOne), 1);
    assert_eq!(s.power(&t, copier), 3);
}

#[test]
fn source_leaves_in_response_skips_copy_prompt() {
    let (t, mut s, p, mut x) = game_two();
    let copier = put(&mut s, &t, p, "Test Copier");
    let bear = card_in(&t, &mut s, p, "Test Bear", Zone::Graveyard);
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    event::move_one(&mut s, &t, &mut x.events, bear, Zone::Exile, Reason::Exile).unwrap();
    assert_eq!(s.triggers().len(), 1);
    // Remove the copier from the battlefield before the trigger resolves.
    s.move_object(&mut Sink::off(), copier, Zone::Graveyard, Place::Top)
        .unwrap();
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    assert!(step_to_choice(&t, &mut s, &mut x).is_none());
}

#[test]
fn two_spirits_resolve_independently_with_choice_or_decline() {
    let (t, mut s, p, mut x) = game_two();
    let first = put(&mut s, &t, p, "Test Copier");
    let second = put(&mut s, &t, p, "Test Copier");
    let bear = card_in(&t, &mut s, p, "Test Bear", Zone::Graveyard);
    let relic = card_in(&t, &mut s, p, "Test Relic", Zone::Graveyard);
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    let mut both = Bitboard::single(bear);
    both.insert(relic);
    event::move_batch(
        &mut s,
        &t,
        &mut x.events,
        both,
        Zone::Exile,
        Reason::Exile,
        Entry::default(),
    )
    .unwrap();
    assert_eq!(s.triggers().len(), 2, "each Copier triggers once");

    // First resolving trigger: choose the second card (index 1).
    let d1 = step_to_choice(&t, &mut s, &mut x).expect("first copier choice");
    assert_eq!(d1.len(), 3, "Bear + Relic + Decline");
    apply(&mut s, &t, &mut x, &mut Replay, Choice(1));

    // Second resolving trigger: decline (Opt::Done is last, index 2).
    let d2 = step_to_choice(&t, &mut s, &mut x).expect("second copier choice");
    assert_eq!(d2.len(), 3);
    assert_eq!(d2.candidates.option(Choice(2)), Some(Opt::Done));
    apply(&mut s, &t, &mut x, &mut Replay, Choice(2));
    assert!(step_to_choice(&t, &mut s, &mut x).is_none());

    let names = [s.name(&t, first), s.name(&t, second)];
    assert!(names.contains(&"Test Copier"));
    assert!(names.iter().any(|&n| n == "Test Bear" || n == "Test Relic"));
    assert_eq!(s.counters(first).get(CounterKind::PlusOne), 1);
    assert_eq!(s.counters(second).get(CounterKind::PlusOne), 1);
}

#[test]
fn both_seats_and_three_players_only_trigger_for_own_graveyard() {
    // Seat P1 in a two-player game.
    {
        let (t, mut s, _, mut x) = game_two();
        let p0_copier = put(&mut s, &t, Seat::P0, "Test Copier");
        let p1_copier = put(&mut s, &t, Seat::P1, "Test Copier");
        let p1_bear = card_in(&t, &mut s, Seat::P1, "Test Bear", Zone::Graveyard);
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

        event::move_one(
            &mut s,
            &t,
            &mut x.events,
            p1_bear,
            Zone::Exile,
            Reason::Exile,
        )
        .unwrap();
        assert_eq!(s.triggers().len(), 1);
        let d = step_to_choice(&t, &mut s, &mut x).expect("P1 choice");
        assert_eq!(d.player, Seat::P1);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        assert!(step_to_choice(&t, &mut s, &mut x).is_none());

        assert_eq!(s.name(&t, p1_copier), "Test Bear");
        assert_eq!(s.counters(p1_copier).get(CounterKind::PlusOne), 1);
        assert_eq!(s.name(&t, p0_copier), "Test Copier");
        assert_eq!(s.counters(p0_copier).get(CounterKind::PlusOne), 0);
    }

    // Three-player game: P2's graveyard leaving triggers neither P0's nor P1's Copier;
    // P1's graveyard leaving triggers only P1's Copier.
    {
        let (t, mut s, mut x) = game_three();
        let p0_copier = put(&mut s, &t, Seat::P0, "Test Copier");
        let p1_copier = put(&mut s, &t, Seat::P1, "Test Copier");
        let p2_bear = card_in(&t, &mut s, Seat::P2, "Test Bear", Zone::Graveyard);
        let p1_bear = card_in(&t, &mut s, Seat::P1, "Test Bear", Zone::Graveyard);
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

        event::move_one(
            &mut s,
            &t,
            &mut x.events,
            p2_bear,
            Zone::Exile,
            Reason::Exile,
        )
        .unwrap();
        assert_eq!(s.triggers().len(), 0, "P2 leaving triggers nobody");

        event::move_one(
            &mut s,
            &t,
            &mut x.events,
            p1_bear,
            Zone::Exile,
            Reason::Exile,
        )
        .unwrap();
        assert_eq!(s.triggers().len(), 1);
        let d = step_to_choice(&t, &mut s, &mut x).expect("P1 choice in 3-player game");
        assert_eq!(d.player, Seat::P1);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        assert!(step_to_choice(&t, &mut s, &mut x).is_none());

        assert_eq!(s.name(&t, p1_copier), "Test Bear");
        assert_eq!(s.counters(p1_copier).get(CounterKind::PlusOne), 1);
        assert_eq!(s.name(&t, p0_copier), "Test Copier");
        assert_eq!(s.counters(p0_copier).get(CounterKind::PlusOne), 0);
    }
}
