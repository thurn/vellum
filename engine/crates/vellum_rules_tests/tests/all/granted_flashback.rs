//! Flashback a static ability grants the cards of a graveyard during its controller's turn, for
//! their mana cost or a fixed cost, with test-only cards.

use vellum_card::effect::build::{counter, gain_life, target, you};
use vellum_card::{FlashbackCost, TargetKind, TargetSpec};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Condition, Face, LayerSpec, ManaCost, Modification, Objects, Players, Types,
};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

/// "You gain 2 life." for {2}, an instant.
static INSTANT: CardDef = vellum_card::card(
    "Test Granted Instant",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::generic(2),
        abilities: &[Ability::spell().effect(&gain_life(you(), 2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You gain 3 life." for {3}, a sorcery.
static SORCERY: CardDef = vellum_card::card(
    "Test Granted Sorcery",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(3),
        abilities: &[Ability::spell().effect(&gain_life(you(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::card(
    "Test Granted Bear",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell."
static COUNTER: CardDef = vellum_card::card(
    "Test Granted Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "During your turn, each instant card in your graveyard has flashback. The flashback cost is
/// equal to that card's mana cost."
static INSTANTS: LayerSpec = grant(
    &[
        Filter::Owned(&Players::You),
        Filter::InZone(Zone::Graveyard),
        Filter::Types(Types::INSTANT),
    ],
    &[Modification::GrantFlashback {
        cost: FlashbackCost::ItsManaCost,
    }],
);

/// "During your turn, each sorcery and creature card in your graveyard has flashback {1}."
static OTHERS: LayerSpec = grant(
    &[
        Filter::Owned(&Players::You),
        Filter::InZone(Zone::Graveyard),
        Filter::Types(Types::SORCERY.union(Types::CREATURE)),
    ],
    &[Modification::GrantFlashback {
        cost: FlashbackCost::Generic(1),
    }],
);

const fn grant(cards: &'static [Filter], modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::Everywhere(Filter::All(cards)),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications,
    }
}

static GRANTER: CardDef = vellum_card::card(
    "Test Flashback Granter",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::static_ability(&INSTANTS),
            Ability::static_ability(&OTHERS),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &INSTANT, &SORCERY, &BEAR, &COUNTER, &GRANTER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Granted Instant"),
    (2, "Test Granted Sorcery"),
    (2, "Test Granted Bear"),
    (1, "Test Granted Counter"),
    (1, "Test Flashback Granter"),
];

/// A game with the granter and `lands` lands on P0's battlefield.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

fn finish_casting(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

#[test]
fn a_card_is_cast_for_its_mana_cost_or_the_fixed_cost_and_exiled() {
    for (card, paid, life) in [(INSTANT.name, 2, 22), (SORCERY.name, 1, 23)] {
        let mut g = game(3);
        let spell = g.give(g.me, card, Zone::Graveyard);
        g.pick(cast(spell));
        finish_casting(&mut g);
        assert_eq!(tapped(&g), paid, "{card}");
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), life);
        assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    }
}

#[test]
fn a_cost_that_cannot_be_paid_offers_no_cast() {
    let mut g = game(1);
    let instant = g.give(g.me, INSTANT.name, Zone::Graveyard);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Graveyard);
    assert!(!g.offers_cast(instant));
    assert!(g.offers_cast(sorcery));
}

#[test]
fn a_countered_spell_is_exiled() {
    let mut g = game(3);
    let spell = g.give(g.me, INSTANT.name, Zone::Graveyard);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(cast(spell));
    finish_casting(&mut g);
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

/// The grant is of its controller's turn and graveyard, and makes no creature card castable
/// (see CR 702.34a): "if the resulting spell is an instant or sorcery spell".
#[test]
fn only_instants_and_sorceries_of_its_controller_have_it_in_their_turn() {
    let mut g = game(3);
    let instant = g.give(g.me, INSTANT.name, Zone::Graveyard);
    let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
    let theirs = g.give(g.them, INSTANT.name, Zone::Graveyard);
    let decision = g.current();
    assert!(index_of(&decision, cast(instant)).is_some());
    assert!(index_of(&decision, cast(bear)).is_none());
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(instant));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.them).contains(theirs));

    g.at(g.them, TurnStep::PrecombatMain);
    g.current();
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(instant));
}
