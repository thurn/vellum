//! Flashback a static ability grants the cards of a graveyard during its controller's turn, for
//! their mana cost or a fixed cost, and flashback for a cost with colored mana that a resolved
//! effect gives, with test-only cards.

use vellum_card::effect::build::{
    cards_in, counter, gain_flashback, gain_flashback_paying, gain_life, target, you,
};
use vellum_card::{
    Amount, CastingOption, Castings, Effect, FaceIx, FlashbackCost, TargetKind, TargetSpec, mana,
};

use super::cast::{Game, cast, index_of};
use super::{DUAL, LAND};
use crate::facade::card::{
    Ability, CardDef, Condition, Face, LayerSpec, ManaCost, Modification, Objects, Players, Types,
};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{Duration, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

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

const IN_YOUR_GRAVEYARD: Objects = cards_in(
    Zone::Graveyard,
    &you(),
    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
);

/// The colored flashback cost most of the givers below give.
const COLORED: ManaCost = mana("{1}{W}{U}");

/// "Each instant and sorcery card in your graveyard gains flashback {1}{W}{U} until end of turn."
static GIVES_COLORED: CardDef = vellum_card::card(
    "Test Give Colored Flashback",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_flashback_paying(IN_YOUR_GRAVEYARD, COLORED))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The same with flashback {W}.
static GIVES_WHITE: CardDef = vellum_card::card(
    "Test Give White Flashback",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&gain_flashback_paying(IN_YOUR_GRAVEYARD, mana("{W}")))
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The same with flashback for each card's mana cost.
static GIVES_ITS_COST: CardDef = vellum_card::card(
    "Test Give Its Cost",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_flashback(IN_YOUR_GRAVEYARD))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You gain X life." for {X}{W}.
static X_SPELL: CardDef = vellum_card::card(
    "Test Granted X",
    &[Face {
        types: Types::SORCERY,
        cost: mana("{X}{W}"),
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You gain 1 life.", with no mana cost.
static NO_COST: CardDef = vellum_card::card(
    "Test Granted No Cost",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// "You gain 4 life. Flashback {4}" for {9}.
static PRINTED: CardDef = vellum_card::card(
    "Test Granted Printed",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(9),
        casting: &[CastingOption::Flashback {
            cost: ManaCost::generic(4),
            parts: &[],
        }],
        abilities: &[Ability::spell().effect(&gain_life(you(), 4))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Each sorcery card in your graveyard has flashback {1}{W}{U}." during its controller's turn.
static STANDING: LayerSpec = grant(
    &[
        Filter::Owned(&Players::You),
        Filter::InZone(Zone::Graveyard),
        Filter::Types(Types::SORCERY),
    ],
    &[Modification::GrantFlashback {
        cost: FlashbackCost::Mana(COLORED),
    }],
);

static STANDING_GRANTER: CardDef = vellum_card::card(
    "Test Colored Granter",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&STANDING)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static COLORED_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DUAL,
    &INSTANT,
    &SORCERY,
    &BEAR,
    &COUNTER,
    &GIVES_COLORED,
    &GIVES_WHITE,
    &GIVES_ITS_COST,
    &X_SPELL,
    &NO_COST,
    &PRINTED,
    &STANDING_GRANTER,
    &GRANTER,
]);
const COLORED_DECK: &Decklist = &[
    (20, "Test Land"),
    (10, "Test Dual"),
    (2, "Test Granted Instant"),
    (2, "Test Granted Sorcery"),
    (1, "Test Granted Bear"),
    (1, "Test Granted Counter"),
    (1, "Test Give Colored Flashback"),
    (1, "Test Give White Flashback"),
    (1, "Test Give Its Cost"),
    (1, "Test Granted X"),
    (1, "Test Granted No Cost"),
    (1, "Test Granted Printed"),
    (1, "Test Colored Granter"),
    (1, "Test Flashback Granter"),
];

/// A game where P0 has `plains` lands that make white mana and `duals` that make white or blue.
fn colored_game(plains: usize, duals: usize) -> Game {
    let mut g = Game::with(&COLORED_CARDS, COLORED_DECK, Profile::EXACT);
    for (count, land) in [(plains, LAND.name), (duals, DUAL.name)] {
        for _ in 0..count {
            g.give(g.me, land, Zone::Battlefield);
        }
    }
    g
}

/// P0 casts the free instant `giver` and it resolves.
fn resolve_giver(g: &mut Game, giver: &CardDef) {
    let giver = g.give(g.me, giver.name, Zone::Hand);
    g.pick(cast(giver));
    g.pass_both();
}

/// The cast of `slot` for the flashback cost `cost` that an effect gave it.
fn for_mana(g: &Game, slot: Slot, cost: ManaCost) -> Opt {
    let place = (g.t.keyed_grants().flashback(cost)).expect("a card of the game gives that cost");
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(place.number()),
    }
}

fn offered(g: &mut Game, option: Opt) -> bool {
    index_of(&g.current(), option).is_some()
}

#[test]
fn a_colored_flashback_cost_is_paid_with_its_colors_and_the_card_exiled() {
    // Three lands that make only white mana can't pay {1}{W}{U}.
    let mut g = colored_game(3, 0);
    let spell = g.give(g.me, SORCERY.name, Zone::Graveyard);
    let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
    resolve_giver(&mut g, &GIVES_COLORED);
    let option = for_mana(&g, spell, COLORED);
    assert!(!offered(&mut g, option));
    assert!(!g.offers_cast(spell));

    let mut g = colored_game(2, 1);
    let spell = g.give(g.me, SORCERY.name, Zone::Graveyard);
    assert!(!g.offers_cast(spell));
    resolve_giver(&mut g, &GIVES_COLORED);
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(spell));
    // Its mana cost, {3}, is no way to cast it, though three lands could pay that.
    assert!(!offered(&mut g, cast(spell)));
    assert!(!g.offers_cast(bear));
    g.pick(option);
    finish_casting(&mut g);
    assert_eq!(tapped(&g), 3);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 23);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    assert_eq!(g.s.cast_permissions().count(), 0);
}

#[test]
fn a_countered_spell_cast_for_a_colored_flashback_cost_is_exiled() {
    let mut g = colored_game(2, 1);
    let spell = g.give(g.me, INSTANT.name, Zone::Graveyard);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    resolve_giver(&mut g, &GIVES_COLORED);
    let option = for_mana(&g, spell, COLORED);
    g.pick(option);
    finish_casting(&mut g);
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 20);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

/// Flashback changes no timing (see CR 702.34a), and "until end of turn" ends it (see CR 514.2).
#[test]
fn a_colored_flashback_keeps_the_cards_timing_and_ends_with_the_turn() {
    let mut g = colored_game(2, 1);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Graveyard);
    let instant = g.give(g.me, INSTANT.name, Zone::Graveyard);
    let theirs = g.give(g.them, INSTANT.name, Zone::Graveyard);
    resolve_giver(&mut g, &GIVES_COLORED);
    let [sorcery, instant, theirs] =
        [sorcery, instant, theirs].map(|slot| for_mana(&g, slot, COLORED));
    assert!(offered(&mut g, sorcery) && offered(&mut g, instant));
    assert!(!offered(&mut g, theirs));
    g.at(g.me, TurnStep::Upkeep);
    assert!(!offered(&mut g, sorcery) && offered(&mut g, instant));
    g.at(g.me, TurnStep::PrecombatMain);
    g.s.expire(Duration::EndOfTurn);
    assert!(!offered(&mut g, sorcery) && !offered(&mut g, instant));
}

/// An X in the mana cost is 0, since that cost isn't paid (see CR 107.3b), and a card with no mana
/// cost can be cast for the flashback cost it was given (see CR 118.6a).
#[test]
fn a_colored_flashback_cost_replaces_an_x_and_a_missing_mana_cost() {
    for (card, life) in [(&X_SPELL, 20), (&NO_COST, 21)] {
        let mut g = colored_game(4, 2);
        let spell = g.give(g.me, card.name, Zone::Graveyard);
        resolve_giver(&mut g, &GIVES_COLORED);
        let option = for_mana(&g, spell, COLORED);
        g.pick(option);
        finish_casting(&mut g);
        assert_eq!(tapped(&g), 3, "{}", card.name);
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), life, "{}", card.name);
        assert_eq!(g.s.object(spell).zone(), Zone::Exile);
    }
}

/// A card with several flashback costs may be cast for any one of them, whether each is printed or
/// given, whatever the order they were given in (see CR 118.9a).
#[test]
fn a_card_with_several_flashback_costs_is_cast_for_any_of_them() {
    let printed = |slot| Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    for givers in [
        [&GIVES_COLORED, &GIVES_WHITE, &GIVES_ITS_COST],
        [&GIVES_ITS_COST, &GIVES_WHITE, &GIVES_COLORED],
    ] {
        for (paid, way) in [(1, 0), (3, 1), (4, 2), (9, 3)] {
            let mut g = colored_game(8, 1);
            let spell = g.give(g.me, PRINTED.name, Zone::Graveyard);
            // Its mana cost was no way to cast it before an effect gave it flashback for that.
            assert!(offered(&mut g, printed(spell)) && !offered(&mut g, cast(spell)));
            for giver in givers {
                resolve_giver(&mut g, giver);
            }
            let ways = [
                for_mana(&g, spell, mana("{W}")),
                for_mana(&g, spell, COLORED),
                printed(spell),
                cast(spell),
            ];
            for option in ways {
                assert!(offered(&mut g, option), "{option:?}");
            }
            g.pick(ways[way]);
            finish_casting(&mut g);
            assert_eq!(tapped(&g), paid);
            g.pass_both();
            assert_eq!(g.s.player(g.me).life(), 24);
            assert_eq!(g.s.object(spell).zone(), Zone::Exile);
        }
    }
}

#[test]
fn a_static_ability_gives_flashback_for_a_colored_cost() {
    let mut g = colored_game(2, 1);
    let spell = g.give(g.me, SORCERY.name, Zone::Graveyard);
    let instant = g.give(g.me, INSTANT.name, Zone::Graveyard);
    g.give(g.me, STANDING_GRANTER.name, Zone::Battlefield);
    // The game works out what static abilities do as it next asks for a decision.
    g.current();
    assert!(castable_from_graveyard(&g.s, &g.t, g.me).contains(spell));
    assert!(!castable_from_graveyard(&g.s, &g.t, g.me).contains(instant));
    assert!(!offered(&mut g, cast(spell)));
    let option = for_mana(&g, spell, COLORED);
    g.pick(option);
    finish_casting(&mut g);
    assert_eq!(tapped(&g), 3);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

/// The sorcery has flashback {1} and flashback {1}{W}{U}, each from a static ability.
#[test]
fn two_static_abilities_give_a_card_either_flashback_cost() {
    for granters in [[&GRANTER, &STANDING_GRANTER], [&STANDING_GRANTER, &GRANTER]] {
        for (colored, paid) in [(false, 1), (true, 3)] {
            let mut g = colored_game(2, 1);
            let spell = g.give(g.me, SORCERY.name, Zone::Graveyard);
            for granter in granters {
                g.give(g.me, granter.name, Zone::Battlefield);
            }
            let ways = [cast(spell), for_mana(&g, spell, COLORED)];
            assert!(ways.into_iter().all(|way| offered(&mut g, way)));
            g.pick(ways[usize::from(colored)]);
            finish_casting(&mut g);
            assert_eq!(tapped(&g), paid);
            g.pass_both();
            assert_eq!(g.s.object(spell).zone(), Zone::Exile);
        }
    }
}
