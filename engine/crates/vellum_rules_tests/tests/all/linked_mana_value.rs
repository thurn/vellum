//! An exchange of control of two targets, the second of which has "equal or lesser mana value"
//! than the first, as Puca's Mischief says: which pairs are offered (see CR 601.2c), and what
//! happens when one of them has changed before the exchange (see CR 608.2b and CR 701.12a).

use vellum_card::effect::build::{
    create_tokens, exchange_control, may, modify, nonland, nth_target, return_to_hand, target,
    turn_face_down, you, yours,
};
use vellum_card::{Duration, Filter, Modification, Players, TargetSpec, TurnStep};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Trigger, Types};
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, Seat, State, Step, apply, next,
};

/// "Target nonland permanent you control."
const MINE: TargetSpec = TargetSpec::permanent(Filter::All(&[nonland(), yours()]));
/// "Target nonland permanent an opponent controls with equal or lesser mana value."
const THEIRS: TargetSpec = TargetSpec::permanent(Filter::All(&[
    nonland(),
    Filter::Whose(&Players::EachOpponent),
]))
.with_mana_value_at_most_target(0);

const INSTANT: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::INSTANT);

static TRADE: CardDef = vellum_card::definition::card(
    "Test Value Trade",
    &[INSTANT.abilities(&[Ability::spell()
        .targeting(&[MINE, THEIRS])
        .effect(&may(you(), &exchange_control(target(), nth_target(1))))])],
);

/// "At the beginning of your upkeep, you may exchange control of ..."
static MISCHIEF: CardDef = vellum_card::definition::card(
    "Test Mischief",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .targeting(&[MINE, THEIRS])
                .effect(&may(you(), &exchange_control(target(), nth_target(1)))),
        ])],
);

static HIDE: CardDef = vellum_card::definition::card(
    "Test Value Hide",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&turn_face_down(target()))])],
);
static BOUNCE: CardDef = vellum_card::definition::card(
    "Test Value Bounce",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&return_to_hand(target()))])],
);
static TAKE: CardDef = vellum_card::definition::card(
    "Test Value Take",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])],
);

/// A token with no mana cost, so its mana value is 0.
static TOKEN: CardDef = vellum_card::definition::card(
    "Test Value Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
static MINT: CardDef = CardDef {
    tokens: &[&TOKEN],
    ..vellum_card::definition::card(
        "Test Value Mint",
        &[INSTANT.abilities(&[Ability::spell().effect(&create_tokens(
            Players::EachOpponent,
            &TOKEN,
            1,
        ))])],
    )
};

const fn creature(cost: vellum_card::ManaCost) -> Face {
    Face::EMPTY
        .cost(cost)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
}
static ONE: CardDef =
    vellum_card::definition::card("Test Value One", &[creature(vellum_card::mana("{1}"))]);
static TWO: CardDef =
    vellum_card::definition::card("Test Value Two", &[creature(vellum_card::mana("{2}"))]);
static THREE: CardDef =
    vellum_card::definition::card("Test Value Three", &[creature(vellum_card::mana("{3}"))]);
/// Mana value 1 on the battlefield, where X is 0.
static WITH_X: CardDef =
    vellum_card::definition::card("Test Value X", &[creature(vellum_card::mana("{X}{1}"))]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TRADE, &MISCHIEF, &HIDE, &BOUNCE, &TAKE, &MINT, &ONE, &TWO, &THREE, &WITH_X,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, TRADE.name),
    (1, MISCHIEF.name),
    (2, HIDE.name),
    (1, BOUNCE.name),
    (1, TAKE.name),
    (1, MINT.name),
    (2, ONE.name),
    (2, TWO.name),
    (2, THREE.name),
    (2, WITH_X.name),
];

/// A game with [`TRADE`] in my hand and `mine` and `theirs` on the battlefield.
fn trading<const M: usize, const T: usize>(
    mine: [&CardDef; M],
    theirs: [&CardDef; T],
) -> (Game, Slot, [Slot; M], [Slot; T]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let trade = g.give(me, TRADE.name, Zone::Hand);
    let mine = mine.map(|card| g.give(me, card.name, Zone::Battlefield));
    let theirs = theirs.map(|card| g.give(them, card.name, Zone::Battlefield));
    (g, trade, mine, theirs)
}

fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

/// The objects that the spell at the bottom of the stack targets.
fn targets(g: &Game) -> Vec<Slot> {
    let targets = g.s.stack()[0].targets.as_slice();
    (targets.iter().filter_map(|target| target.as_object()))
        .map(|object| object.slot)
        .collect()
}

/// Casts the free instant named `name` on `at` in response, and resolves it.
fn respond(g: &mut Game, name: &str, at: Slot) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if g.s
        .stack()
        .last()
        .is_some_and(|entry| entry.targets.is_empty())
    {
        g.pick_object(at);
    }
    g.pass_both();
}

#[test]
fn the_second_target_has_equal_or_lesser_mana_value() {
    let (mut g, trade, [two], [equal, less, with_x, more]) =
        trading([&TWO], [&TWO, &ONE, &WITH_X, &THREE]);
    g.pick(cast(trade));
    assert_eq!(targets(&g), [two]);
    let d = g.current();
    assert!(
        offers(&d, equal) && offers(&d, less) && offers(&d, with_x),
        "{d:?}"
    );
    assert!(!offers(&d, more), "{d:?}");
    g.pick_object(equal);
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(two), g.them);
    assert_eq!(g.s.controller(equal), g.me);
}

/// {X} on the battlefield is 0, so this creature pairs with one of {1}.
#[test]
fn x_is_zero_on_the_battlefield() {
    let (mut g, trade, [one], [with_x]) = trading([&ONE], [&WITH_X]);
    g.pick(cast(trade));
    assert_eq!(targets(&g), [one, with_x]);
}

#[test]
fn a_permanent_without_a_partner_is_no_first_target() {
    let (mut g, trade, _, _) = trading([&ONE], [&TWO]);
    assert!(!g.offers_cast(trade));
}

#[test]
fn a_token_without_a_mana_cost_and_a_face_down_permanent_have_value_zero() {
    let (mut g, trade, [one], []) = trading([&ONE], []);
    let mint = g.give(g.me, MINT.name, Zone::Hand);
    g.pick(cast(mint));
    g.pass_both();
    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.object(slot).is_token())
        .expect("a token");
    g.pick(cast(trade));
    assert_eq!(targets(&g), [one, token]);

    let (mut g, trade, [one], [three]) = trading([&ONE], [&THREE]);
    assert!(!g.offers_cast(trade));
    respond(&mut g, HIDE.name, three);
    g.pick(cast(trade));
    assert_eq!(targets(&g), [one, three]);
}

#[test]
fn a_declined_exchange_moves_nothing() {
    let (mut g, trade, [mine], [theirs]) = trading([&TWO], [&ONE]);
    g.pick(cast(trade));
    g.pass_both();
    g.pick(Opt::No);
    assert_eq!(g.s.controller(mine), g.me);
    assert_eq!(g.s.controller(theirs), g.them);
}

/// My creature turned face down falls to 0, below theirs; a target that leaves is illegal; and
/// once I control both, the exchange does nothing (CR 701.12b). No part of it ever happens.
#[test]
fn a_pair_that_no_longer_fits_is_not_exchanged() {
    for (response, on_mine) in [
        (HIDE.name, true),
        (BOUNCE.name, true),
        (BOUNCE.name, false),
        (TAKE.name, false),
    ] {
        let (mut g, trade, [mine], [theirs]) = trading([&TWO], [&ONE]);
        g.pick(cast(trade));
        assert_eq!(targets(&g), [mine, theirs]);
        respond(&mut g, response, if on_mine { mine } else { theirs });
        g.pass_both();
        assert!(!g.is_paused(), "{response}");
        assert!(g.s.stack().is_empty(), "{response}");
        if g.s.object(mine).zone() == Zone::Battlefield {
            assert_eq!(g.s.controller(mine), g.me, "{response}");
        }
        if g.s.object(theirs).zone() == Zone::Battlefield {
            let holder = if response == TAKE.name { g.me } else { g.them };
            assert_eq!(g.s.controller(theirs), holder, "{response}");
        }
    }
}

/// Plays from the opponent's turn into my upkeep. Returns whether the trigger asked its "may".
fn my_upkeep_asks(g: &mut Game) -> bool {
    g.at(g.them, TurnStep::PostcombatMain);
    for _ in 0..40 {
        let d = g.decide();
        if d.kind == DecisionKind::YesNo {
            return true;
        }
        if g.s.turn().active() == g.me && g.s.turn().step() == TurnStep::PrecombatMain {
            return false;
        }
        g.choose(Choice(0));
    }
    panic!("my turn never came");
}

/// The upkeep trigger exchanges a legal pair for good, and with no legal pair it is removed
/// from the stack without asking anything.
#[test]
fn the_upkeep_trigger_needs_a_legal_pair() {
    let (mut g, _, [_, mine], [theirs]) = trading([&MISCHIEF, &TWO], [&TWO]);
    assert!(my_upkeep_asks(&mut g));
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(mine), g.them);
    assert_eq!(g.s.controller(theirs), g.me);
    g.at(g.them, TurnStep::PrecombatMain);
    assert_eq!(g.s.controller(theirs), g.me);

    let (mut g, _, [_, mine], [theirs]) = trading([&MISCHIEF, &ONE], [&TWO]);
    assert!(!my_upkeep_asks(&mut g));
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.controller(mine), g.me);
    assert_eq!(g.s.controller(theirs), g.them);
}

/// With several opponents, any one's permanent can be the second target.
#[test]
fn either_opponents_permanent_is_a_target() {
    fn decide(
        t: &GameTable,
        s: &mut State<Large>,
        x: &mut Scratch<Large>,
    ) -> crate::facade::Decision<Large> {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    let decks = vec![DECK; 3];
    let sideboards: Vec<&[(u8, &str)]> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let others: Vec<Seat> = s.opponents_of(Seat::P0).in_seat_order().collect();
    let mut put = |seat: Seat, name: &str, zone: Zone| {
        let slot = crate::fixture_slots(s.zone(ZoneKey::Of(seat, Zone::Library)))
            .chain(crate::fixture_slots(s.zone(ZoneKey::Of(seat, Zone::Hand))))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            zone,
            Place::Top,
        )
        .unwrap();
        slot
    };
    let trade = put(Seat::P0, TRADE.name, Zone::Hand);
    put(Seat::P0, TWO.name, Zone::Battlefield);
    let first = put(others[0], ONE.name, Zone::Battlefield);
    let second = put(others[1], TWO.name, Zone::Battlefield);
    crate::facade::rederive(&mut s, &t).unwrap();
    let mut x = Scratch::recording();
    let d = decide(&t, &mut s, &mut x);
    let cast_it = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| {
            d.candidates.option(c)
                == Some(Opt::Cast {
                    slot: trade,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                })
        })
        .expect("castable");
    apply(&mut s, &t, &mut x, &mut Replay, cast_it);
    let d = decide(&t, &mut s, &mut x);
    for theirs in [first, second] {
        assert!(
            (0..d.len() as u16).any(|i| d.candidates.object(Choice(i)) == Some(theirs)),
            "{d:?}"
        );
    }
}
