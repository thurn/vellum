//! What the Traps of Zendikar ask of the turn: whether a player searched their library
//! ([`Tally::SearchedLibrary`]), whether an opponent destroyed a noncreature permanent of theirs
//! ([`Tally::NoncreatureDestroyedByOpponent`]) or countered a creature spell they cast
//! ([`Tally::CreatureSpellCounteredByOpponent`]), and how many creatures dealt them damage
//! ([`Tally::DistinctCreaturesDealtDamageTo`]).

use vellum_card::prelude::*;
use vellum_card::{CANT_BE_COUNTERED, ObjectAbility};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{StackEntry, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const SPELL: Face = FREE.types(Types::INSTANT);
const CREATURE: Face = FREE.types(Types::CREATURE).power_toughness(1, 9);
const RELIC: Face = FREE.types(Types::ARTIFACT);

const fn asked(tally: Tally, n: u8) -> Condition {
    Condition::Compare(
        Amount::Tally(Players::You, tally, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

/// Asks all four, so that a game with it keeps them.
static TRAP: CardDef = card(
    "Test Trap",
    &[SPELL.cost(mana("{9}")).casting(&[
        CastingOption::alternative_if(&asked(Tally::SearchedLibrary, 1), ManaCost::NONE, &[]),
        CastingOption::alternative_if(
            &asked(Tally::NoncreatureDestroyedByOpponent, 1),
            ManaCost::NONE,
            &[],
        ),
        CastingOption::alternative_if(
            &asked(Tally::CreatureSpellCounteredByOpponent, 1),
            ManaCost::NONE,
            &[],
        ),
        CastingOption::alternative_if(
            &asked(Tally::DistinctCreaturesDealtDamageTo, 2),
            ManaCost::NONE,
            &[],
        ),
    ])],
);

/// Looks for a planeswalker card, which no deck here has.
static SEEK: CardDef = card(
    "Test Seek",
    &[SPELL.abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::PLANESWALKER),
        Found::RevealToHand,
    ))])],
);
static RUIN: CardDef = card(
    "Test Ruin",
    &[SPELL.abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Any)))])],
);
static TOLL: CardDef = card(
    "Test Toll",
    &[SPELL.abilities(&[Ability::spell().effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::ARTIFACT),
        1,
    ))])],
);
static MEND: CardDef = card(
    "Test Mend",
    &[SPELL.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&regenerate(target()))])],
);
static DENY: CardDef = card(
    "Test Deny",
    &[SPELL.abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])],
);
static ECHO: CardDef = card(
    "Test Echo",
    &[SPELL.abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell(target()))])],
);
static WAKE: CardDef = card(
    "Test Wake",
    &[SPELL.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::AddTypes(Types::CREATURE)],
            Duration::EndOfTurn,
        ))])],
);

/// "{0}: This deals 1 damage to each player." and "Sacrifice this: It deals 1 damage to each
/// player."
const STINGS: &[Ability] = &[
    Ability::activated(Cost::NONE).effect(&STING),
    Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&STING),
];
static STING: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::EachPlayer),
    amount: Amount::Fixed(1),
};
static WASP: CardDef = card("Test Wasp", &[CREATURE.abilities(STINGS)]);
/// An artifact with the power and toughness of the creature that [`WAKE`] makes it.
static STATUE: CardDef = card(
    "Test Statue",
    &[RELIC.power_toughness(1, 9).abilities(STINGS)],
);
static GOLEM: CardDef = card(
    "Test Golem",
    &[CREATURE.types(Types::ARTIFACT.union(Types::CREATURE))],
);
static IDOL: CardDef = card("Test Idol", &[RELIC.keywords(Keywords::INDESTRUCTIBLE)]);
static SURE: CardDef = card(
    "Test Sure Beast",
    &[CREATURE.abilities(&[Ability::rule_change(&CANT_BE_COUNTERED)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TRAP, &SEEK, &RUIN, &TOLL, &MEND, &DENY, &ECHO, &WAKE, &WASP, &STATUE, &GOLEM, &IDOL,
    &SURE,
]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (4, TRAP.name),
    (4, SEEK.name),
    (4, RUIN.name),
    (4, TOLL.name),
    (4, MEND.name),
    (4, DENY.name),
    (4, ECHO.name),
    (4, WAKE.name),
    (4, WASP.name),
    (4, STATUE.name),
    (4, GOLEM.name),
    (4, IDOL.name),
    (4, SURE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// `tally` of the starting player, then of the other.
fn tallied(g: &Game, tally: Tally) -> (i64, i64) {
    let of = |player| g.s.tallied(&g.t, tally, Span::ThisTurn, player);
    (of(g.me), of(g.them))
}

/// Has `player` cast the card named `name` with priority, at `target` if it is asked for one.
fn casts(g: &mut Game, player: Seat, name: &str, target: Option<Slot>) -> Slot {
    let slot = g.give(player, name, Zone::Hand);
    g.s.board().set_priority(player);
    g.pick(cast(slot));
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
    slot
}

/// Resolves the stack, declining every offer to find a card.
fn resolve(g: &mut Game) {
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    g.current();
}

fn stings(g: &mut Game, slot: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    });
}

/// Whether the starting player may cast a Trap for one of its alternative costs.
fn trap_is_free(g: &mut Game) -> bool {
    let trap = g.give(g.me, TRAP.name, Zone::Hand);
    g.s.board().set_priority(g.me);
    g.offers_cast(trap)
}

#[test]
fn a_search_that_finds_nothing_counts_for_the_player_who_searched() {
    let mut g = game();
    let them = g.them;
    casts(&mut g, them, SEEK.name, None);
    assert_eq!(tallied(&g, Tally::SearchedLibrary), (0, 0));
    resolve(&mut g);
    assert_eq!(tallied(&g, Tally::SearchedLibrary), (0, 1));
    assert!(!trap_is_free(&mut g));
    let me = g.me;
    casts(&mut g, me, SEEK.name, None);
    resolve(&mut g);
    assert!(trap_is_free(&mut g));
    // The turn's end forgets it.
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tallied(&g, Tally::SearchedLibrary), (0, 0));
}

#[test]
fn only_noncreature_permanents_an_opponent_destroyed_count() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    for name in [LAND.name, STATUE.name, GOLEM.name, WASP.name, IDOL.name] {
        g.give(me, name, Zone::Battlefield);
    }
    g.give(them, STATUE.name, Zone::Battlefield);
    casts(&mut g, them, RUIN.name, None);
    resolve(&mut g);
    // The land and the Statue, and none of the caster's own.
    assert_eq!(tallied(&g, Tally::NoncreatureDestroyedByOpponent), (2, 0));
    assert!(trap_is_free(&mut g));
}

#[test]
fn a_regenerated_or_sacrificed_permanent_was_not_destroyed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let statue = g.give(me, STATUE.name, Zone::Battlefield);
    casts(&mut g, me, MEND.name, Some(statue));
    resolve(&mut g);
    casts(&mut g, them, RUIN.name, None);
    resolve(&mut g);
    assert!(g.s.object(statue).on_battlefield());
    assert_eq!(tallied(&g, Tally::NoncreatureDestroyedByOpponent), (0, 0));
    casts(&mut g, them, TOLL.name, None);
    resolve(&mut g);
    assert!(!g.s.object(statue).on_battlefield());
    assert_eq!(tallied(&g, Tally::NoncreatureDestroyedByOpponent), (0, 0));
    assert!(!trap_is_free(&mut g));
}

/// The creature spells of the starting player's that count after `caster` casts `name` and
/// `denier` aims a counterspell at it.
fn countered(name: &str, by_opponent: bool) -> (i64, i64) {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let spell = casts(&mut g, me, name, None);
    let denier = if by_opponent { them } else { me };
    casts(&mut g, denier, DENY.name, Some(spell));
    resolve(&mut g);
    tallied(&g, Tally::CreatureSpellCounteredByOpponent)
}

#[test]
fn only_a_creature_spell_an_opponent_countered_counts() {
    assert_eq!(countered(WASP.name, true), (1, 0));
    // An artifact creature spell is a creature spell.
    assert_eq!(countered(GOLEM.name, true), (1, 0));
    assert_eq!(countered(WASP.name, false), (0, 0));
    assert_eq!(countered(STATUE.name, true), (0, 0));
    assert_eq!(countered(SURE.name, true), (0, 0));
}

#[test]
fn a_countered_copy_of_a_creature_spell_was_not_cast() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let spell = casts(&mut g, me, WASP.name, None);
    casts(&mut g, me, ECHO.name, Some(spell));
    g.pass_both();
    let copy = (g.s.stack().iter())
        .filter_map(StackEntry::spell)
        .find(|object| object.slot != spell)
        .expect("the copy is on the stack");
    casts(&mut g, them, DENY.name, Some(copy.slot));
    g.pass_both();
    assert!(!g.s.is_current(copy));
    let tally = Tally::CreatureSpellCounteredByOpponent;
    assert_eq!(tallied(&g, tally), (0, 0));
    casts(&mut g, them, DENY.name, Some(spell));
    g.pass_both();
    assert_eq!(tallied(&g, tally), (1, 0));
}

#[test]
fn a_creature_that_deals_damage_twice_counts_once_for_each_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let tally = Tally::DistinctCreaturesDealtDamageTo;
    let wasp = g.give(me, WASP.name, Zone::Battlefield);
    let statue = g.give(me, STATUE.name, Zone::Battlefield);
    for source in [wasp, wasp, statue] {
        stings(&mut g, source, 0);
        resolve(&mut g);
    }
    assert_eq!(tallied(&g, tally), (1, 1));
    assert!(!trap_is_free(&mut g));
    // It dealt damage before it was a creature, and now deals some as one.
    casts(&mut g, me, WAKE.name, Some(statue));
    resolve(&mut g);
    stings(&mut g, statue, 0);
    resolve(&mut g);
    assert_eq!(tallied(&g, tally), (2, 2));
    assert!(trap_is_free(&mut g));
    // Whoever controls the creature.
    let other = g.give(them, WASP.name, Zone::Battlefield);
    g.s.board().set_priority(them);
    stings(&mut g, other, 0);
    resolve(&mut g);
    assert_eq!(tallied(&g, tally), (3, 3));
}

#[test]
fn a_creature_that_left_first_counts_once_by_last_known_information() {
    let mut g = game();
    let me = g.me;
    let tally = Tally::DistinctCreaturesDealtDamageTo;
    let wasp = g.give(me, WASP.name, Zone::Battlefield);
    let statue = g.give(me, STATUE.name, Zone::Battlefield);
    stings(&mut g, wasp, 0);
    stings(&mut g, wasp, 1);
    assert!(!g.s.object(wasp).on_battlefield());
    resolve(&mut g);
    assert_eq!(g.s.player(me).life(), 18);
    assert_eq!(tallied(&g, tally), (1, 1));
    // A sacrificed artifact is still no creature.
    stings(&mut g, statue, 1);
    resolve(&mut g);
    assert_eq!(tallied(&g, tally), (1, 1));
}
