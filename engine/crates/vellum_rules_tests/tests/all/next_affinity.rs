//! "The next noncreature spell you cast this turn has affinity for artifacts."
//! (`SpellCost::NextAffinity`), with test-only cards ([CR 702.41a]): "“Affinity for [text]” means
//! “This spell costs {1} less to cast for each [text] you control.”"
//!
//! [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a

use vellum_card::definition::card;
use vellum_card::effect::build::{change_rule, gain_life, you};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Duration, Face, Filter, ManaColor, ManaSet, Players,
    RuleChange, SpellCost, Types, mana,
};

use super::cast::{Game, ISLAND, cast};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "The next noncreature spell you cast this turn has affinity for artifacts." for {0}. It is a
/// noncreature spell itself.
static RECIPE: CardDef = card(
    "Next Recipe",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::Not(&Filter::Types(Types::CREATURE)),
                SpellCost::NextAffinity(&Filter::Types(Types::ARTIFACT)),
            ),
            Duration::EndOfTurn,
        ))])],
);
/// "You gain 1 life." for {3}{U}.
static BALM: CardDef = card(
    "Next Balm",
    &[Face::EMPTY
        .cost(mana("{3}{U}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static BEAST: CardDef = card(
    "Next Beast",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);
static RELIC: CardDef = card("Next Relic", &[Face::EMPTY.types(Types::ARTIFACT)]);
/// "{T}, Sacrifice this artifact: Add {U}."
static PETAL: CardDef = card(
    "Next Petal",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(mana("{0}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Blue),
        )])],
);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &RECIPE, &BALM, &BEAST, &RELIC, &PETAL]);
const DECK: &Decklist = &[
    (20, ISLAND.name),
    (4, RECIPE.name),
    (4, BALM.name),
    (4, BEAST.name),
    (8, RELIC.name),
    (4, PETAL.name),
];

/// A game in which the player controls `islands` Islands and one of each of `permanents`.
fn game(islands: usize, permanents: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    for permanent in permanents {
        g.give(g.me, permanent.name, Zone::Battlefield);
    }
    g
}

/// Puts `card` on the stack with the first payment offered.
fn put_on_stack(g: &mut Game, card: Slot) {
    g.pick(cast(card));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

fn casts(g: &mut Game, card: Slot) {
    put_on_stack(g, card);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn tapped_islands(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

/// The artifacts are counted as the spell is cast, so one that arrives after the effect began
/// counts, and an opponent's does not. The effect is over once such a spell is cast.
#[test]
fn it_counts_the_casters_artifacts_as_the_spell_is_cast_and_then_ends() {
    let mut g = game(4, &[&RELIC]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    g.give(g.me, RELIC.name, Zone::Battlefield);
    g.give(g.them, RELIC.name, Zone::Battlefield);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    casts(&mut g, balm);
    assert_eq!(tapped_islands(&g), 2, "{{3}}{{U}} less two");
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(!g.offers_cast(balm), "two Islands are left");
}

/// It takes off generic mana alone.
#[test]
fn colored_mana_is_still_paid() {
    let mut g = game(1, &[&RELIC; 5]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    casts(&mut g, balm);
    assert_eq!(tapped_islands(&g), 1);
    let mut g = game(0, &[&RELIC; 5]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(!g.offers_cast(balm));
}

/// A creature spell costs as much as ever and leaves the effect for a later spell.
#[test]
fn a_spell_the_filter_refuses_leaves_it() {
    let mut g = game(2, &[&RELIC; 3]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    let beast = g.give(g.me, BEAST.name, Zone::Hand);
    casts(&mut g, beast);
    assert_eq!(tapped_islands(&g), 1);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    casts(&mut g, balm);
    assert_eq!(tapped_islands(&g), 2);
}

/// Each effect counts every artifact, and both end with the one spell (see CR 702.41b).
#[test]
fn two_effects_each_lower_the_same_spell() {
    let mut g = game(2, &[&RELIC, &RELIC]);
    for _ in 0..2 {
        let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
        put_on_stack(&mut g, recipe);
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    casts(&mut g, balm);
    assert_eq!(
        tapped_islands(&g),
        1,
        "{{3}}{{U}} less four, and never {{U}}"
    );
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(!g.offers_cast(balm));
}

/// The total cost is locked in before mana is made (see CR 601.2f), so an artifact sacrificed for
/// its mana still counts.
#[test]
fn an_artifact_sacrificed_for_mana_still_counts() {
    let mut g = game(0, &[&PETAL, &RELIC, &RELIC]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    casts(&mut g, balm);
    assert_eq!(g.s.object(balm).zone(), Zone::Graveyard);
}

/// It ends with the turn, though no spell used it.
#[test]
fn it_ends_with_the_turn() {
    let mut g = game(1, &[&RELIC; 3]);
    let recipe = g.give(g.me, RECIPE.name, Zone::Hand);
    casts(&mut g, recipe);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(g.offers_cast(balm));
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn || g.current().player != g.me {
        if g.current().kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(!g.offers_cast(balm));
}
