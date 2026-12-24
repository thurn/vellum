//! Mana of any type for some spells ([`vellum_card::Governed::SpendAnyTypeToCast`], see CR 609.4b)
//! and a permission to play exiled cards that a filter accepts
//! ([`vellum_card::Governed::PlayFromExile`]).

use vellum_card::{Governed, RuleChange, When};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Condition, Face, ManaCost, Players, Types, mana};
use crate::facade::casting::castable_from_exile;
use crate::facade::filter::Filter;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "You can spend mana of any type to cast creature spells."
static KEEPER: CardDef = vellum_card::card(
    "Test Zookeeper",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAnyTypeToCast(Filter::Types(Types::CREATURE)),
            when: When::AsUsual,
        })])],
);

/// "During your turn, you may play cards you don't own from exile, and mana of any type can be
/// spent to cast those spells."
static THIEF: CardDef = vellum_card::card(
    "Test Thief",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExile {
                cards: Filter::Not(&Filter::Owned(&Players::You)),
                any_mana: true,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::TurnOf(Players::You))])],
);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

static COLORLESS: CardDef = vellum_card::card(
    "Test Colorless Creature",
    &[Face {
        cost: mana("{C}{G}"),
        ..CREATURE
    }],
);
static PHYREXIAN: CardDef = vellum_card::card(
    "Test Phyrexian Creature",
    &[Face {
        cost: mana("{G}{G/P}"),
        ..CREATURE
    }],
);
static INSTANT: CardDef = vellum_card::card(
    "Test Green Instant",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &KEEPER, &THIEF, &COLORLESS, &PHYREXIAN, &INSTANT]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, KEEPER.name),
    (4, THIEF.name),
    (4, COLORLESS.name),
    (4, PHYREXIAN.name),
    (4, INSTANT.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// White mana pays {C} and {G} of a creature spell and nothing of an instant.
#[test]
fn any_mana_pays_the_symbols_of_creature_spells_alone() {
    for permitted in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, LAND.name, Zone::Battlefield);
        g.give(me, LAND.name, Zone::Battlefield);
        if permitted {
            g.give(me, KEEPER.name, Zone::Battlefield);
        }
        let creature = g.give(me, COLORLESS.name, Zone::Hand);
        let instant = g.give(me, INSTANT.name, Zone::Hand);
        assert!(!g.offers_cast(instant));
        assert_eq!(g.offers_cast(creature), permitted);
        if permitted {
            g.pick(cast(creature));
            g.pass_both();
            assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
        }
    }
}

/// With one land the Phyrexian symbol is still paid with life, and the other with any mana.
#[test]
fn a_phyrexian_symbol_is_still_paid_with_life() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    g.give(me, KEEPER.name, Zone::Battlefield);
    let creature = g.give(me, PHYREXIAN.name, Zone::Hand);
    let life = g.s.player(me).life();
    assert!(g.offers_cast(creature));
    g.pick(cast(creature));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(me).life(), life - 2);
}

/// The permission covers another player's cards, lands among them, in its controller's turn, and
/// lets no other player play them.
#[test]
fn exiled_cards_of_others_are_played_in_your_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, THIEF.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let theirs = g.give(them, INSTANT.name, Zone::Exile);
    let land = g.give(them, LAND.name, Zone::Exile);
    let mine = g.give(me, INSTANT.name, Zone::Exile);
    assert!(g.offers_cast(theirs));
    assert!(!g.offers_cast(mine));
    let shown = castable_from_exile(&g.s, &g.t, me);
    assert!(shown.contains(theirs) && shown.contains(land) && !shown.contains(mine));
    assert!(castable_from_exile(&g.s, &g.t, them).is_empty());
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.controller(land), me);
    assert_eq!(g.s.player(me).lands_played(), 1);

    g.main(them);
    g.current();
    assert!(castable_from_exile(&g.s, &g.t, me).is_empty());
}
