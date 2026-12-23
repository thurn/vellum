//! Endure, with test-only cards: who chooses, who creates the token once the permanent has left,
//! and what a whole set of permanents does.
//!
//! Implements: none. Exercises CR 701.63 (endure).

use vellum_card::prelude::*;
use vellum_card::{KeywordEffect, Subject};

use crate::Other as _;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Seat;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const fn instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// The X/X Spirit token.
static SPIRIT: CardDef = card(
    "Test Spirit",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::sized_by_x()],
        ..Face::EMPTY
    }],
);

const fn endures(objects: Objects, n: u8) -> KeywordEffect {
    KeywordEffect::Endure {
        objects,
        count: Amount::Fixed(n),
        token: &SPIRIT,
    }
}

static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);

/// A 1/1 with "When this creature enters, it endures 2."
static ENDURER: CardDef = card(
    "Test Endurer",
    &[Face {
        abilities: &[when_enters(&Effect::Keyword(&endures(this(), 2)))],
        ..creature(1, 1)
    }],
)
.creating(&[&SPIRIT]);

/// "Whenever another creature enters, it endures 1."
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ])),
        ))
        .effect(&Effect::Keyword(&endures(Objects::TriggeredOn, 1)))],
        ..Face::EMPTY
    }],
)
.creating(&[&SPIRIT]);

/// "Target creature endures 3."
static ONE_ENDURES: CardDef = card(
    "Test Fortitude",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Keyword(&endures(target(), 3)))])],
)
.creating(&[&SPIRIT]);

/// "Each creature endures 1."
static ALL_ENDURE: CardDef = card(
    "Test Mass Fortitude",
    &[instant(&[Ability::spell().effect(&Effect::Keyword(
        &endures(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            1,
        ),
    ))])],
)
.creating(&[&SPIRIT]);

/// "Return target creature to its owner's hand. It endures 1."
static RETURNED_ENDURES: CardDef = card(
    "Test Last Stand",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::Keyword(&endures(target(), 1)),
        ]))])],
)
.creating(&[&SPIRIT]);

/// "Gain control of target creature."
static STEAL: CardDef = card(
    "Test Steal",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])],
);

static BOUNCE: CardDef = card(
    "Test Bounce",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ENDURER,
    &WARDEN,
    &ONE_ENDURES,
    &ALL_ENDURE,
    &RETURNED_ENDURES,
    &STEAL,
    &BOUNCE,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Bear"),
    (1, "Test Endurer"),
    (1, "Test Warden"),
    (1, "Test Fortitude"),
    (1, "Test Mass Fortitude"),
    (1, "Test Last Stand"),
    (1, "Test Steal"),
    (1, "Test Bounce"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// `player`, who has priority, casts the free card named `name`.
fn casts(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    slot
}

/// How many Spirits `player` controls that are `size`/`size`.
fn spirits(g: &mut Game, player: Seat, size: i64) -> usize {
    g.current();
    (g.s.battlefield().iter())
        .filter(|&&slot| {
            let derived = g.s.derived(slot);
            g.s.definition_name(&g.t, slot) == SPIRIT.name
                && g.s.controller(slot) == player
                && i64::from(derived.power) == size
                && i64::from(derived.toughness) == size
        })
        .count()
}

fn plus_ones(g: &Game, slot: Slot) -> u32 {
    g.s.counters_of(slot, CounterKind::PlusOne).into()
}

/// The open endure question is `player`'s, about `slot`, and offers N `n`.
fn asked(g: &mut Game, player: Seat, slot: Slot, n: u16) {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Endure);
    assert_eq!(d.prompt.most, n);
    assert_eq!(d.player, player);
    assert_eq!(d.about.sole(), Some(slot));
}

#[test]
fn the_controller_of_the_permanent_chooses_and_not_the_spells() {
    for counters in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.me.other());
        let bear = g.give(them, BEAR.name, Zone::Battlefield);
        casts(&mut g, me, ONE_ENDURES.name);
        g.pass_both();
        asked(&mut g, them, bear, 3);
        g.pick(if counters { Opt::Yes } else { Opt::No });
        assert_eq!(plus_ones(&g, bear), if counters { 3 } else { 0 });
        assert_eq!(spirits(&mut g, them, 3), usize::from(!counters));
        assert_eq!(spirits(&mut g, me, 3), 0);
    }
}

#[test]
fn each_of_several_permanents_endures_by_itself_in_turn_order() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    casts(&mut g, me, ALL_ENDURE.name);
    g.pass_both();
    asked(&mut g, me, mine, 1);
    g.pick(Opt::No);
    asked(&mut g, them, theirs, 1);
    g.pick(Opt::Yes);
    assert_eq!((plus_ones(&g, mine), plus_ones(&g, theirs)), (0, 1));
    assert_eq!(spirits(&mut g, me, 1), 1);
    assert_eq!(spirits(&mut g, them, 1), 0);
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

/// A creature stolen and returned to its owner's hand while its own enters ability is on the
/// stack: the thief controlled it last, so the thief creates the token.
#[test]
fn the_last_controller_of_a_source_that_left_creates_the_token() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    let hands = give_answers(&mut g, me, them);
    casts(&mut g, me, ENDURER.name);
    g.pass_both();
    stolen_and_returned(&mut g, hands);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(spirits(&mut g, them, 2), 1);
    assert_eq!(spirits(&mut g, me, 2), 0);
}

/// The same, for the object the ability triggered on.
#[test]
fn the_last_controller_of_a_triggering_creature_that_left_creates_the_token() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    g.give(me, WARDEN.name, Zone::Battlefield);
    let hands = give_answers(&mut g, me, them);
    casts(&mut g, me, BEAR.name);
    g.pass_both();
    stolen_and_returned(&mut g, hands);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(spirits(&mut g, them, 1), 1);
    assert_eq!(spirits(&mut g, me, 1), 0);
}

/// Puts Test Steal in `them`'s hand and Test Bounce in `me`'s.
fn give_answers(g: &mut Game, me: Seat, them: Seat) -> [Slot; 2] {
    [
        g.give(them, STEAL.name, Zone::Hand),
        g.give(me, BOUNCE.name, Zone::Hand),
    ]
}

/// The opponent gains control of the only creature, and then its owner returns it to their
/// hand, with the endure trigger on the stack all along.
fn stolen_and_returned(g: &mut Game, [steal, bounce]: [Slot; 2]) {
    assert_eq!(g.s.stack().len(), 1, "the endure trigger");
    g.pick(Opt::Pass);
    g.pick(cast(steal));
    g.pass_both();
    g.pick(cast(bounce));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "the endure trigger");
}

/// "It endures" of a target the same spell just returned to a hand: its controller creates the
/// token.
#[test]
fn a_target_the_spell_moved_first_makes_its_controllers_token() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    g.give(them, BEAR.name, Zone::Battlefield);
    casts(&mut g, me, RETURNED_ENDURES.name);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(spirits(&mut g, them, 1), 1);
    assert_eq!(spirits(&mut g, me, 1), 0);
}
