//! Web-slinging that a rule change gives spells ("Each legendary spell you cast that's one or
//! more colors has web-slinging {1}."), and the counters a creature enters with for what its
//! web-slinging returned, each on a test-only card.

use vellum_card::effect::build::{create_copy, target, you};
use vellum_card::{
    Amount, Colors, Condition, CostAction, ManaColor, Objects, Players, Replacement, RuleChange,
    Supertypes,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingKind, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost,
    TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    cost: ManaCost::generic(4),
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};
const LEGEND: Face = Face {
    supertypes: Supertypes::LEGENDARY,
    colors: Colors::WHITE,
    ..CREATURE
};
const SLINGING: CastingOption =
    CastingOption::keyed(CostKeyword::WebSlinging, ManaCost::generic(1));

/// The {3} creature that gives web-slinging {1}.
static GIVER: CardDef = vellum_card::card(
    "Test Web Giver",
    &[Face {
        cost: ManaCost::generic(3),
        abilities: &[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), Filter::Colored]),
            CostKeyword::WebSlinging,
            ManaCost::generic(1),
        ))],
        ..CREATURE
    }],
);
static WHITE_LEGEND: CardDef = vellum_card::card("Test White Legend", &[LEGEND]);
static COLORLESS_LEGEND: CardDef = vellum_card::card(
    "Test Colorless Legend",
    &[Face {
        colors: Colors::NONE,
        ..LEGEND
    }],
);
static WHITE_COMMONER: CardDef = vellum_card::card(
    "Test White Commoner",
    &[Face {
        supertypes: Supertypes::NONE,
        ..LEGEND
    }],
);
static RETURNED_MANA_VALUE: Replacement = Replacement::enters_with_counters(
    CounterKind::PlusOne,
    &Amount::ManaValue(Objects::Paid(CostAction::ReturnToHand)),
);
/// "Web-slinging {1}. If this creature was cast using web-slinging, it enters with X +1/+1
/// counters on it, where X is the mana value of the returned creature."
static COUNTER: CardDef = vellum_card::card(
    "Test Web Counter",
    &[Face {
        casting: &[SLINGING],
        abilities: &[Ability::replacing(&RETURNED_MANA_VALUE)
            .only_if(&Condition::Paid(CastingKind::WebSlinging))],
        ..LEGEND
    }],
);
/// The same counters on a creature with no web-slinging of its own.
static UNPRINTED: CardDef = vellum_card::card(
    "Test Unprinted Counter",
    &[Face {
        abilities: &[Ability::replacing(&RETURNED_MANA_VALUE)],
        ..LEGEND
    }],
);
/// {X}{2}, a 2/2.
static VARIABLE: CardDef = vellum_card::card(
    "Test Variable",
    &[Face {
        cost: ManaCost {
            x: 1,
            ..ManaCost::generic(2)
        },
        ..CREATURE
    }],
);
/// A legendary creature with retrace.
static RETRACER: CardDef = vellum_card::card(
    "Test Retracing Legend",
    &[Face {
        casting: &[CastingOption::Retrace],
        ..LEGEND
    }],
);
/// {0}: "Create a token that's a copy of target creature."
static COPIER: CardDef = vellum_card::card(
    "Test Web Copier",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Permanent, Filter::Any)])
            .effect(&create_copy(you(), target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static WHITE_LAND: CardDef = vellum_card::card(
    "Test White Land",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(vellum_card::ManaSet::one(
            ManaColor::White,
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &WHITE_LEGEND,
    &COLORLESS_LEGEND,
    &WHITE_COMMONER,
    &COUNTER,
    &UNPRINTED,
    &VARIABLE,
    &RETRACER,
    &COPIER,
    &WHITE_LAND,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Web Giver"),
    (1, "Test White Legend"),
    (1, "Test Colorless Legend"),
    (1, "Test White Commoner"),
    (2, "Test Web Counter"),
    (1, "Test Unprinted Counter"),
    (1, "Test Variable"),
    (1, "Test Retracing Legend"),
    (1, "Test Web Copier"),
    (1, "Test White Land"),
];

const PRINTED: Castings = Castings::only(0);
const GRANTED: Castings = Castings::NONE.with_keyed(0);

const fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// A game where P0 has one land, so that a {4} spell is cast only for web-slinging {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g
}

/// Puts `name` onto P0's battlefield tapped.
fn tapped(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    g.s.board().set_tapped(slot, true);
    slot
}

fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), with(slot, costs)).is_some()
}

/// Casts `slot` for `costs` and resolves it, returning `returned` for it.
fn sling(g: &mut Game, slot: Slot, costs: Castings, returned: Slot) {
    g.pick(with(slot, costs));
    while g.current().kind != DecisionKind::Priority {
        if index_of(&g.current(), Opt::Object(returned)).is_some() {
            g.pick_object(returned);
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(g.s.object(returned).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
}

fn counters(g: &Game, slot: Slot) -> u32 {
    u32::from(g.s.counters_of(slot, CounterKind::PlusOne))
}

#[test]
fn only_a_colored_legendary_spell_is_given_web_slinging() {
    for (card, given) in [
        (&WHITE_LEGEND, true),
        (&COLORLESS_LEGEND, false),
        (&WHITE_COMMONER, false),
    ] {
        let mut g = game();
        let spell = g.give(g.me, card.name, Zone::Hand);
        tapped(&mut g, VARIABLE.name);
        assert!(!offered(&mut g, spell, GRANTED), "nothing gives it");
        g.give(g.me, GIVER.name, Zone::Battlefield);
        assert_eq!(offered(&mut g, spell, GRANTED), given, "{}", card.name);
    }
}

#[test]
fn an_opponents_permanent_gives_web_slinging_to_its_controllers_spells_only() {
    let mut g = game();
    let spell = g.give(g.me, WHITE_LEGEND.name, Zone::Hand);
    tapped(&mut g, VARIABLE.name);
    g.give(g.them, GIVER.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, GRANTED));
}

#[test]
fn a_spell_that_prints_web_slinging_may_be_cast_for_either_cost() {
    for costs in [PRINTED, GRANTED] {
        let mut g = game();
        g.give(g.me, GIVER.name, Zone::Battlefield);
        let spell = g.give(g.me, COUNTER.name, Zone::Hand);
        let bear = tapped(&mut g, VARIABLE.name);
        assert!(offered(&mut g, spell, PRINTED) && offered(&mut g, spell, GRANTED));
        // Only one alternative cost is applied (see CR 118.9a).
        assert!(!offered(&mut g, spell, PRINTED.with_keyed(0)));
        sling(&mut g, spell, costs, bear);
    }
}

/// The ability may leave with the creature it returns, once the cost is announced.
#[test]
fn the_permanent_that_gives_web_slinging_may_be_returned_for_it() {
    let mut g = game();
    let giver = tapped(&mut g, GIVER.name);
    let spell = g.give(g.me, UNPRINTED.name, Zone::Hand);
    sling(&mut g, spell, GRANTED, giver);
    assert_eq!(counters(&g, spell), 3, "the {{3}} creature returned");
}

#[test]
fn a_card_cast_from_a_graveyard_is_given_web_slinging() {
    let mut g = game();
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let spell = g.give(g.me, RETRACER.name, Zone::Graveyard);
    let bear = tapped(&mut g, VARIABLE.name);
    let costs = PRINTED.with_keyed(0);
    assert!(!offered(&mut g, spell, costs), "no land card to discard");
    let land = g.give(g.me, LAND.name, Zone::Hand);
    assert!(offered(&mut g, spell, costs));
    assert!(!offered(&mut g, spell, GRANTED), "retrace is still needed");
    sling(&mut g, spell, costs, bear);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
}

/// CR 202.3e: "X is treated as 0 while the object is not on the stack".
#[test]
fn x_counts_as_zero_in_the_returned_creatures_mana_value() {
    let mut g = game();
    let spell = g.give(g.me, COUNTER.name, Zone::Hand);
    let returned = tapped(&mut g, VARIABLE.name);
    sling(&mut g, spell, PRINTED, returned);
    assert_eq!(counters(&g, spell), 2);
}

/// Makes a token that is a copy of `original`.
fn copy_token(g: &mut Game, original: Slot) -> Slot {
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(original);
    }
    g.pass_both();
    let name = g.s.definition_name(&g.t, original);
    g.s.battlefield()
        .iter()
        .copied()
        .find(|&slot| slot != original && g.s.definition_name(&g.t, slot) == name)
        .expect("the token copy")
}

#[test]
fn a_returned_token_has_the_mana_value_of_what_it_copies() {
    let mut g = game();
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    let token = copy_token(&mut g, giver);
    g.s.board().set_tapped(token, true);
    let spell = g.give(g.me, COUNTER.name, Zone::Hand);
    g.pick(with(spell, PRINTED));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(giver).zone(), Zone::Battlefield);
    assert_eq!(counters(&g, spell), 3);
}

/// A copy was not cast, so nothing was returned for it. The copy has the legendary original's
/// name, so the legend rule asks for one of the two, and the token is kept.
#[test]
fn a_token_copy_of_the_creature_enters_with_no_counters() {
    let mut g = game();
    let spell = g.give(g.me, COUNTER.name, Zone::Hand);
    let returned = tapped(&mut g, GIVER.name);
    sling(&mut g, spell, PRINTED, returned);
    let token = copy_token(&mut g, spell);
    assert_eq!(counters(&g, token), 0);
    assert_eq!(counters(&g, spell), 3);
}

#[test]
fn a_game_without_the_rule_has_no_capability_for_it() {
    let g = Game::with(
        &CARDS,
        &[(40, "Test Land"), (1, "Test Web Counter")],
        Profile::EXACT,
    );
    assert!(!g.t.can(Capability::KeyedCostRule));
    assert!(game().t.can(Capability::KeyedCostRule));
}
