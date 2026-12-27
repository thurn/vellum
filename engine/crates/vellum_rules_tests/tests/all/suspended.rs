//! What says "suspended card": a target that may be a permanent or a card in exile, a cost that
//! takes a counter from either, and counters put on or removed from both at once. Tested through
//! the decisions of games with test-only cards.

use vellum_card::effect::build::{add_counters, permanents, remove_counters, return_to_hand, this};
use vellum_card::effect::build::{modify, target};
use vellum_card::filter::with_counter;
use vellum_card::{
    Cost, CostPart, Modal, Mode, Modification, Objects, Purpose, SUSPEND_CAST, SUSPEND_UPKEEP,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::card::{
    Ability, CardDef, Face, FaceIx, ManaCost, ObjectAbility, TargetSpec, Types,
};
use crate::facade::decision::{Choice, Opt};
use crate::facade::filter::{Evaluate as _, Filter};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Decklist, PlayerSet, Profile};

const TIME: CounterKind = CounterKind::Time;
const W: ManaCost = ManaCost::new(0, [1, 0, 0, 0, 0, 0]);

/// A free 2/2 with "Suspend 1—{W}".
static BEAR: CardDef = vellum_card::card(
    "Test Suspended Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::suspend(1, W), SUSPEND_UPKEEP, SUSPEND_CAST],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A 1/1 without suspend.
static PLAIN: CardDef = vellum_card::card(
    "Test Plain Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {0} instant: "Return target nonland permanent or suspended card to its owner's hand."
static BOUNCE: CardDef = vellum_card::card(
    "Test Bounce",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent_or_exiled(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ]),
                Filter::Suspended,
            ])))
            .effect(&return_to_hand(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
const SUSPENDED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::Suspended,
};
/// {0} instant: "Choose one — Remove two time counters from each permanent and each suspended card;
/// or put two time counters on each permanent with a time counter on it and each suspended card."
static DUST: CardDef = vellum_card::card(
    "Test Dust",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &remove_counters(Objects::And(&permanents(Filter::Any), &SUSPENDED), TIME, 2),
                &[],
            ),
            Mode::new(
                &add_counters(
                    Objects::And(&permanents(with_counter(TIME)), &SUSPENDED),
                    TIME,
                    2,
                ),
                &[],
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Remove a time counter from a permanent you control or suspended card you own: This creature
/// gets +2/+0 until end of turn."
static RIFT: CardDef = vellum_card::card(
    "Test Rift",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::part(
            &CostPart::remove_counter_from_permanent_or_suspended(TIME),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            vellum_card::Duration::EndOfTurn,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &PLAIN, &BOUNCE, &DUST, &RIFT]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Suspended Bear"),
    (4, "Test Plain Creature"),
    (2, "Test Bounce"),
    (2, "Test Dust"),
    (2, "Test Rift"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Leaves `n` time counters on the object in `slot`, in whichever zone it is.
fn put(g: &mut Game, slot: Slot, n: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let has = g.s.counters_of(slot, TIME);
    if has > 0 {
        let _ = g.s.remove_counters(object, TIME, has, false);
    }
    if n > 0 {
        let _ = g.s.add_counters(object, TIME, n, false).unwrap();
    }
}

fn time(g: &Game, slot: Slot) -> i64 {
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, TIME))
}

fn is_suspended(g: &Game, slot: Slot) -> bool {
    Filter::Suspended.matches(&g.s, &g.t, slot, g.me, &vellum_card::Words::NONE)
}

fn activation(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    }
}

/// See CR 702.62b: "A card is “suspended” if it's in the exile zone, has suspend, and has a time
/// counter on it."
#[test]
fn a_suspended_card_is_in_exile_with_suspend_and_a_time_counter() {
    let mut g = game();
    let mut with_counter_in = |name, zone, n| {
        let slot = g.give(g.me, name, zone);
        put(&mut g, slot, n);
        is_suspended(&g, slot)
    };
    assert!(with_counter_in(BEAR.name, Zone::Exile, 1));
    assert!(!with_counter_in(BEAR.name, Zone::Exile, 0));
    assert!(!with_counter_in(PLAIN.name, Zone::Exile, 1));
    assert!(!with_counter_in(BEAR.name, Zone::Battlefield, 1));
}

#[test]
fn a_card_given_suspend_is_suspended_and_a_face_down_one_is_not() {
    let mut g = game();
    let given = g.give(g.me, PLAIN.name, Zone::Exile);
    put(&mut g, given, 1);
    g.s.mark(given, vellum_kernel::memos::ObjectMarks::SUSPEND)
        .unwrap();
    assert!(is_suspended(&g, given));

    let hidden = g.give(g.me, BEAR.name, Zone::Exile);
    put(&mut g, hidden, 1);
    g.s.turn_face_down_in_exile(hidden, PlayerSet::NOBODY, false);
    assert!(!is_suspended(&g, hidden), "it has no text");
}

#[test]
fn either_players_suspended_card_and_nonland_permanents_are_targets() {
    let mut g = game();
    let mine = g.give(g.me, BEAR.name, Zone::Exile);
    let theirs = g.give(g.them, BEAR.name, Zone::Exile);
    let spent = g.give(g.me, BEAR.name, Zone::Exile);
    let counted = g.give(g.me, PLAIN.name, Zone::Exile);
    let creature = g.give(g.them, PLAIN.name, Zone::Battlefield);
    let land = g.give(g.them, LAND.name, Zone::Battlefield);
    for (slot, n) in [(mine, 1), (theirs, 2), (counted, 1), (land, 1)] {
        put(&mut g, slot, n);
    }
    let bounce = g.give(g.me, BOUNCE.name, Zone::Hand);
    g.pick(cast(bounce));
    let d = g.current();
    for (slot, legal) in [
        (mine, true),
        (theirs, true),
        (creature, true),
        (spent, false),
        (counted, false),
        (land, false),
    ] {
        assert_eq!(object_index(&d, slot).is_some(), legal, "{slot:?} in {d:?}");
    }
    g.pick_object(theirs);
    g.pass_both();
    assert_eq!(g.s.object(theirs).zone(), Zone::Hand);
    assert_eq!(g.s.object(theirs).owner(), Some(g.them));
}

/// See CR 608.2b: a target is checked again as the spell resolves.
#[test]
fn a_card_that_lost_its_last_time_counter_is_an_illegal_target() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Exile);
    put(&mut g, bear, 1);
    g.give(g.them, PLAIN.name, Zone::Battlefield);
    let bounce = g.give(g.me, BOUNCE.name, Zone::Hand);
    g.pick(cast(bounce));
    g.pick_object(bear);
    put(&mut g, bear, 0);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Exile);
    assert_eq!(g.s.object(bounce).zone(), Zone::Graveyard);
}

/// A permanent of each player with a time counter and one without, and a card in each player's
/// exile, in that order, under each mode of `DUST`.
#[test]
fn counters_change_on_permanents_and_suspended_cards_at_once() {
    for (mode, expected) in [(0, [1, 0, 0, 1, 1]), (1, [5, 3, 0, 5, 5])] {
        let mut g = game();
        let slots = [
            g.give(g.me, PLAIN.name, Zone::Battlefield),
            g.give(g.them, PLAIN.name, Zone::Battlefield),
            g.give(g.them, PLAIN.name, Zone::Battlefield),
            g.give(g.me, BEAR.name, Zone::Exile),
            g.give(g.them, BEAR.name, Zone::Exile),
        ];
        for (&slot, n) in slots.iter().zip([3, 1, 0, 3, 3]) {
            put(&mut g, slot, n);
        }
        let other = g.give(g.me, PLAIN.name, Zone::Exile);
        put(&mut g, other, 3);
        let dust = g.give(g.me, DUST.name, Zone::Hand);
        g.pick(cast(dust));
        g.choose(Choice(mode));
        g.pass_both();
        assert_eq!(slots.map(|slot| time(&g, slot)), expected, "mode {mode}");
        assert_eq!(time(&g, other), 3, "a card without suspend isn't suspended");
    }
}

#[test]
fn removing_the_last_counters_offers_each_owner_the_cast() {
    let mut g = game();
    let bears = [g.me, g.them].map(|player| {
        let bear = g.give(player, BEAR.name, Zone::Exile);
        put(&mut g, bear, 2);
        bear
    });
    let dust = g.give(g.me, DUST.name, Zone::Hand);
    g.pick(cast(dust));
    g.choose(Choice(0));
    g.pass_both();
    let _ = g.current();
    assert_eq!(bears.map(|bear| time(&g, bear)), [0, 0]);
    assert_eq!(g.s.stack().len(), 2, "each card's last trigger");
}

#[test]
fn the_cost_takes_a_counter_from_a_permanent_you_control_or_suspended_card_you_own() {
    let mut g = game();
    let rift = g.give(g.me, RIFT.name, Zone::Battlefield);
    let mine = g.give(g.me, BEAR.name, Zone::Exile);
    let theirs = g.give(g.them, BEAR.name, Zone::Exile);
    let their_creature = g.give(g.them, PLAIN.name, Zone::Battlefield);
    let counted = g.give(g.me, PLAIN.name, Zone::Exile);
    for slot in [theirs, their_creature, counted] {
        put(&mut g, slot, 2);
    }
    let offered = |g: &mut Game| {
        let d = g.current();
        super::cast::index_of(&d, activation(rift)).is_some()
    };
    assert!(!offered(&mut g), "nothing of yours has a time counter");

    put(&mut g, mine, 1);
    let creature = g.give(g.me, PLAIN.name, Zone::Battlefield);
    put(&mut g, creature, 1);
    g.pick(activation(rift));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    assert_eq!(d.len(), 2, "{d:?}");
    assert!(object_index(&d, creature).is_some());
    g.pick_object(mine);
    assert_eq!((time(&g, mine), time(&g, creature)), (0, 1));
    // The suspend trigger goes on the stack above the ability that the counter paid for.
    let _ = g.current();
    assert_eq!(g.s.stack().len(), 2);
    let top = g.s.stack().last().unwrap();
    assert!(top.spell().is_none());
    assert_eq!(top.source().map(|source| source.slot), Some(mine));
}

#[test]
fn the_words_name_both_zones() {
    let render = |def: &CardDef| vellum_card_text::render_face(def, FaceIx::FRONT);
    assert_eq!(
        render(&BOUNCE),
        "Return target nonland permanent or suspended card to its owner's hand."
    );
    assert_eq!(
        render(&RIFT),
        "Remove a time counter from a permanent you control or suspended card you own: This \
         creature gets +2/+0 until end of turn."
    );
    assert_eq!(
        render(&DUST),
        "Choose one \u{2014}\n\u{2022} Remove two time counters from each permanent and each \
         suspended card.\n\u{2022} Put two time counters on each permanent with a time counter \
         on it and each suspended card."
    );
}
