//! "If this card is in a graveyard, effects from spells named [name] count it as a card named
//! [name]." ([`Governed::CountedAsNamedBySpell`]), on test-only cards ([CR 113.6b]).
//!
//! [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b

use vellum_card::prelude::*;
use vellum_kernel::Number as _;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone as In;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

const NAME: &str = "Test Burst";

/// "The number of cards named Test Burst in all graveyards".
const BURSTS: Amount = Amount::Count(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Named(NAME),
});

static GAIN: Effect = Effect::GainLife {
    player: Players::You,
    amount: BURSTS,
};

const fn instant(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

/// "You gain 1 life for each card named Test Burst in all graveyards."
static BURST: CardDef = card(NAME, &[instant(&[Ability::spell().effect(&GAIN)])]);

/// The same words on a spell with another name.
static OTHER: CardDef = card("Test Other", &[instant(&[Ability::spell().effect(&GAIN)])]);

static AS_BURST: RuleChange = RuleChange::counted_as_named(NAME);

static HAND: CardDef = card(
    "Test Farmhand",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&AS_BURST).in_graveyard()])],
);

/// "When this enchantment enters, you gain 1 life for each card named Test Burst in all
/// graveyards.", for {0}.
static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[when_enters(&GAIN)])],
);

/// "Cards in graveyards lose all abilities."
static JAILER: CardDef = card(
    "Test Jailer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::InZone(Zone::Graveyard)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BURST, &OTHER, &HAND, &SHRINE, &JAILER]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, NAME),
    (2, OTHER.name),
    (4, HAND.name),
    (2, SHRINE.name),
    (2, JAILER.name),
];

/// A game with a Farmhand and a Burst in the active player's graveyard, and a Farmhand in the
/// opponent's.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, HAND.name, In::Graveyard);
    g.give(me, NAME, In::Graveyard);
    g.give(them, HAND.name, In::Graveyard);
    g
}

/// How much life the active player gains as they cast `name` and everything resolves.
fn gained(g: &mut Game, name: &str) -> i64 {
    let me = g.me;
    let before = g.s.player(me).life().to_i64();
    let slot = g.give(me, name, In::Hand);
    g.pick(cast(slot));
    while g.current().kind != DecisionKind::Priority || !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    g.s.player(me).life().to_i64() - before
}

#[test]
fn a_spell_with_the_name_counts_the_card_in_every_graveyard() {
    assert_eq!(gained(&mut game(), NAME), 3);
}

#[test]
fn a_card_on_the_battlefield_or_in_a_hand_is_not_counted() {
    let mut g = game();
    let me = g.me;
    g.give(me, HAND.name, In::Battlefield);
    g.give(me, HAND.name, In::Hand);
    assert_eq!(gained(&mut g, NAME), 3);
}

#[test]
fn a_spell_with_another_name_counts_only_real_names() {
    assert_eq!(gained(&mut game(), OTHER.name), 1);
}

#[test]
fn an_ability_counts_only_real_names() {
    assert_eq!(gained(&mut game(), SHRINE.name), 1);
}

#[test]
fn a_card_that_lost_its_abilities_in_the_graveyard_is_not_counted() {
    let mut g = game();
    let me = g.me;
    g.give(me, JAILER.name, In::Battlefield);
    assert_eq!(gained(&mut g, NAME), 1);
}
