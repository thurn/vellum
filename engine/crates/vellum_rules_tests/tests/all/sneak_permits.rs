//! Permissions to cast creature spells from a graveyard, for their own costs with a counter
//! (`Governed::CastFromGraveyard`) and for sneak alone (`Governed::GraveyardKeyed`), and from the
//! top of a library with a counter (`Governed::CastTopWithCounter`), with test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use super::sneak::play_to;
use crate::facade::ids::Slot;
use crate::facade::state::TurnStep;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

/// "Creature cards in your graveyard have sneak {2}. You may cast creature spells from your graveyard
/// using their sneak abilities."
static TEACHER: CardDef = card(
    "Test Sneak Teacher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &const {
                rule(Governed::GraveyardKeyed {
                    cards: Filter::Types(Types::CREATURE),
                    keyword: CostKeyword::Sneak,
                    cost: mana("{2}"),
                })
            },
        )])],
);

const SMALL_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[power_at_most(1), toughness_at_most(1)]),
]);

/// "You may cast creature spells with power or toughness 1 or less from your graveyard. If you cast a
/// spell this way, that creature enters with a finality counter on it."
static SMALL: CardDef = card(
    "Test Small Returns",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &const {
                rule(Governed::CastFromGraveyard {
                    spells: SMALL_CREATURES,
                    parts: &[],
                    enters_with: Some(CounterKind::Finality),
                })
            },
        )])],
);

/// "You may cast spells from the top of your library. If you cast a creature spell this way, that
/// creature enters with an additional +1/+1 counter on it."
static TOP: CardDef = card(
    "Test Top Counter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &const {
                rule(Governed::CastTopWithCounter {
                    spells: Filter::Any,
                    counter: CounterKind::PlusOne,
                })
            },
        )])],
);

/// A 1/1 creature for {1} with "Sneak {1}".
static SNEAK: CardDef = card(
    "Test Small Sneaker",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(mana("{1}"))
        .power_toughness(1, 1)
        .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}"))])],
);

const YOUR_GRAVEYARD: Amount =
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any));

/// A creature for {1} whose power and toughness are each the number of cards in your graveyard.
static GROWS: CardDef = card(
    "Test Grave Counter",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(mana("{1}"))
        .power_toughness(0, 0)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&YOUR_GRAVEYARD, &YOUR_GRAVEYARD)],
        })])],
);

/// A 2/2 for {1}, and an artifact for {1}.
static BEAR: CardDef = card(
    "Test Permit Bear",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(mana("{1}"))
        .power_toughness(2, 2)],
);
static RELIC: CardDef = card(
    "Test Permit Relic",
    &[Face::EMPTY.types(Types::ARTIFACT).cost(mana("{1}"))],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &TEACHER, &SMALL, &TOP, &SNEAK, &GROWS, &BEAR, &RELIC]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, TEACHER.name),
    (2, SMALL.name),
    (2, TOP.name),
    (4, SNEAK.name),
    (2, GROWS.name),
    (4, BEAR.name),
    (2, RELIC.name),
];

const PRINTED: Castings = Castings::only(0);
const GIVEN: Castings = Castings::NONE.with_keyed(0);

/// A game with `permanents` and `lands` lands under the player with the turn, before combat.
fn with(permanents: &[&CardDef], lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in permanents {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

const fn cast_for(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Goes to the declare blockers step with an unblocked bear, which it returns.
fn attack(g: &mut Game) -> Slot {
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.at(g.me, TurnStep::BeginningOfCombat);
    play_to(g, TurnStep::DeclareBlockers, &[(bear, None)], &[]);
    bear
}

/// Makes the cast `option`, answering with the first choice, until its caster has priority again, and
/// has the spell resolve.
fn resolves(g: &mut Game, option: Opt) {
    g.pick(option);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
}

fn counters(g: &Game, slot: Slot, kind: CounterKind) -> i64 {
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, kind))
}

#[test]
fn a_game_that_gives_sneak_in_a_graveyard_has_its_window() {
    let g = with(&[&TEACHER], 0);
    assert!(g.t.can(Capability::SneakWindow) && g.t.can(Capability::CastsFromGraveyard));
}

#[test]
fn sneak_given_in_a_graveyard_is_the_only_cast_from_there() {
    let mut g = with(&[&TEACHER], 4);
    let other = g.give(g.me, BEAR.name, Zone::Graveyard);
    let relic = g.give(g.me, RELIC.name, Zone::Graveyard);
    let theirs = g.give(g.them, SNEAK.name, Zone::Graveyard);
    g.main(g.me);
    assert!(!g.offers_cast(other), "the main phase");
    attack(&mut g);
    let d = g.current();
    assert!(index_of(&d, cast_for(other, GIVEN)).is_some());
    assert!(index_of(&d, cast(other)).is_none(), "its own mana cost");
    assert!(!g.offers_cast(relic), "no creature card");
    assert!(!g.offers_cast(theirs), "another player's graveyard");
}

#[test]
fn a_sneak_cast_from_a_graveyard_uses_no_other_permission() {
    // Both permissions accept the 1/1, and only a cast by the other one gives it a counter.
    for costs in [PRINTED, GIVEN] {
        let mut g = with(&[&TEACHER, &SMALL], 4);
        let spell = g.give(g.me, SNEAK.name, Zone::Graveyard);
        let bear = attack(&mut g);
        resolves(&mut g, cast_for(spell, costs));
        assert_eq!(g.s.object(bear).zone(), Zone::Hand);
        assert_eq!(counters(&g, spell, CounterKind::Finality), 0);
        assert!(g.s.object(spell).is_attacking());
    }
}

#[test]
fn a_printed_sneak_is_paid_under_a_permission_for_the_cards_own_costs() {
    let mut g = with(&[&SMALL], 4);
    let spell = g.give(g.me, SNEAK.name, Zone::Graveyard);
    attack(&mut g);
    let d = g.current();
    assert!(
        index_of(&d, cast_for(spell, GIVEN)).is_none(),
        "nothing gives it"
    );
    resolves(&mut g, cast_for(spell, PRINTED));
    assert_eq!(counters(&g, spell, CounterKind::Finality), 1);
    assert!(g.s.object(spell).is_attacking());
}

#[test]
fn the_power_of_a_card_in_a_graveyard_is_the_one_its_ability_defines() {
    // Alone in the graveyard it is a 1/1, and beside another card a 2/2 (see CR 604.3).
    let mut g = with(&[&SMALL], 1);
    let grows = g.give(g.me, GROWS.name, Zone::Graveyard);
    g.main(g.me);
    assert!(g.offers_cast(grows));
    let mut g = with(&[&SMALL], 1);
    let grows = g.give(g.me, GROWS.name, Zone::Graveyard);
    g.give(g.me, RELIC.name, Zone::Graveyard);
    g.main(g.me);
    assert!(!g.offers_cast(grows));
}

#[test]
fn only_a_creature_cast_from_the_top_enters_with_the_counter() {
    for (def, expected) in [(&BEAR, 1), (&RELIC, 0)] {
        // Two permissions, of which the cast uses one.
        let mut g = with(&[&TOP, &TOP], 1);
        g.main(g.me);
        let spell = g.on_top(g.me, def.name);
        resolves(&mut g, cast(spell));
        assert_eq!(counters(&g, spell, CounterKind::PlusOne), expected);
    }
}
