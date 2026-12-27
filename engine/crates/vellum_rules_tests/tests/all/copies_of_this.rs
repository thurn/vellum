//! "Creatures you control enter as a copy of this creature"
//! ([`Replacement::enter_as_copies_of_this`]), with test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::events::{create_tokens, with_game};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::TokenEntry;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const CREATURE: Face = FREE.types(Types::CREATURE);
const YOURS: Filter = Filter::All(&[creature(), yours()]);
const COPIES: &[Ability] = &[Ability::replacing(
    &const { Replacement::enter_as_copies_of_this(&YOURS) },
)];
const BURIED: Objects = cards_in(vellum_card::Zone::Graveyard, &you(), creature());

static SOURCE: CardDef = card(
    "Test Source",
    &[CREATURE.power_toughness(6, 6).abilities(COPIES)],
);
static OTHER: CardDef = card(
    "Test Other Source",
    &[CREATURE.power_toughness(3, 3).abilities(COPIES)],
);
static PLAIN: CardDef = card("Test Plain", &[CREATURE.power_toughness(1, 1)]);
/// What it says of its own entering is not said of the copy.
static WORDY: CardDef = card(
    "Test Wordy",
    &[CREATURE.power_toughness(1, 1).abilities(&[
        Ability::replacing(
            &const { Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::Fixed(2)) },
        ),
        Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 5)),
    ])],
);
static CLONE: CardDef = card(
    "Test Clone",
    &[CREATURE
        .power_toughness(0, 9)
        .abilities(&[Ability::replacing(
            &const { Replacement::enter_as_copy(&Filter::Types(Types::CREATURE), None) },
        )])],
);
static RELIC: CardDef = card("Test Relic", &[FREE.types(Types::ARTIFACT)]);
static RETURN: CardDef = card(
    "Test Return",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&return_to_battlefield(BURIED))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SOURCE, &OTHER, &PLAIN, &WORDY, &CLONE, &RELIC, &RETURN,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SOURCE.name),
    (1, OTHER.name),
    (3, PLAIN.name),
    (1, WORDY.name),
    (1, CLONE.name),
    (1, RELIC.name),
    (1, RETURN.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn power(g: &mut Game, slot: Slot) -> i64 {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.power(&g.t, slot).into()
}

/// The starting player casts the card named `name`, and the spell resolves.
fn enters(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

#[test]
fn your_creatures_enter_as_copies_and_copy_on() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, SOURCE.name, Zone::Battlefield);
    let before = enters(&mut g, PLAIN.name);
    assert_eq!(
        power(&mut g, before),
        1,
        "another player's creature says it"
    );
    g.s.board().place(theirs, Zone::Graveyard).unwrap();
    let source = g.give(me, SOURCE.name, Zone::Battlefield);
    assert_eq!(power(&mut g, before), 1, "it was there already");
    let first = enters(&mut g, PLAIN.name);
    assert_eq!(power(&mut g, first), 6);
    let relic = enters(&mut g, RELIC.name);
    assert!(!g.s.types(&g.t, relic).intersects(Types::CREATURE));
    // The copy says it too, once the original has left.
    g.s.board().place(source, Zone::Graveyard).unwrap();
    let second = enters(&mut g, PLAIN.name);
    assert_eq!(power(&mut g, second), 6);
}

/// The power is a copiable value only as printed, so a counter is not copied (see CR 707.2), and
/// what the entering card says of its own entering does not apply (see CR 614.12).
#[test]
fn a_copy_takes_no_counters_and_loses_its_own_words() {
    let mut g = game();
    let source = g.give(g.me, SOURCE.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(source)).unwrap();
    let _ = (g.s)
        .add_counters(object, CounterKind::PlusOne, 1, false)
        .unwrap();
    assert_eq!(power(&mut g, source), 7);
    let wordy = enters(&mut g, WORDY.name);
    assert_eq!(power(&mut g, wordy), 6);
    assert!(g.s.stack().is_empty(), "it has no ability to trigger");
}

/// Each token of several enters as a copy, and none is left out as one stack of tokens.
#[test]
fn tokens_enter_as_copies() {
    let mut g = game();
    let source = g.give(g.me, SOURCE.name, Zone::Battlefield);
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut made = None;
    with_game(&g.t, &mut g.s, &mut g.x, source, |game, resolution| {
        let tokens = create_tokens(game, resolution, &PLAIN, 3, TokenEntry::default());
        made = Some(tokens);
    });
    let made = made.expect("tokens");
    assert_eq!(made.count(), 3);
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert!(made.all(|token| i64::from(g.s.power(&g.t, token)) == 6));
}

/// See CR 616.1c: whichever copy effect applies first, a Clone is a copy of the source.
#[test]
fn a_clone_is_not_asked() {
    let mut g = game();
    g.give(g.me, SOURCE.name, Zone::Battlefield);
    g.give(g.them, PLAIN.name, Zone::Battlefield);
    let clone = enters(&mut g, CLONE.name);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(power(&mut g, clone), 6);
}

/// Two sources with the same values give the same copy in either order, so nobody is asked. Two
/// that differ are ordered by the entering creature's controller (see CR 616.1c).
#[test]
fn only_sources_that_differ_are_ordered() {
    let mut g = game();
    g.give(g.me, SOURCE.name, Zone::Battlefield);
    enters(&mut g, PLAIN.name);
    let third = enters(&mut g, PLAIN.name);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(power(&mut g, third), 6);
    let other = g.give(g.me, OTHER.name, Zone::Battlefield);
    let asked = enters(&mut g, PLAIN.name);
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(other));
    assert_eq!(power(&mut g, asked), 3);
}

/// See CR 614.12: only a permanent already on the battlefield applies to what enters.
#[test]
fn what_enters_beside_it_is_itself() {
    let mut g = game();
    let source = g.give(g.me, SOURCE.name, Zone::Graveyard);
    let plain = g.give(g.me, PLAIN.name, Zone::Graveyard);
    enters(&mut g, RETURN.name);
    for slot in [source, plain] {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    }
    assert_eq!(power(&mut g, source), 6);
    assert_eq!(power(&mut g, plain), 1);
}
