//! Openings for a rule change of a permanent's that no ordinary position tells apart from its
//! neighbours. The generator plays them after every other opening of the card, so that the
//! numbers of the scenarios before them stay the same.
//!
//! - A rule that applies only while a count of permanents compares with a number ("can't
//!   attack or block unless you control seven or more lands", "can attack as though it didn't
//!   have defender as long as you control a creature with power 4 or greater") plays its
//!   recipes again from a position where the count is on the other side of the number. The
//!   ordinary positions give player 0 ten lands and few creatures, so without this one the
//!   condition has the same truth in every scenario, and a mutant that changes what the rule
//!   restricts survives.
//! - A rule that changes what spells cost ("enchantment spells you cast cost {1} less") meets
//!   a matching spell cast by each player and a nonmatching spell cast by player 0. Each payment
//!   taps a different number of lands, which the final position shows, so a mutant that changes
//!   the amount, the spells or the players pays differently.
//! - A rule that lets other creatures attack despite defender attacks with a creature with
//!   defender that it covers and one that it doesn't.

use vellum_card::words::Words;
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, CounterKind, Filter, Governed, Objects,
    SpellCost, Subtype, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Permanent};

use super::opening::matches;
use super::{Opening, Recipe, open_recipe, rule_and_layer_recipes};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{CARDS, names, props};

/// The openings of every rule of `def`'s on the battlefield that the module comment lists.
pub(in crate::derive) fn rule_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        let Place::Battlefield(face) = place else {
            continue;
        };
        for ability in def.face(face).abilities {
            let Some(rule) = ability.rule() else {
                continue;
            };
            match rule.what {
                Governed::SpellCosts { spells, change } => {
                    out.extend(cost_openings(def, place, spells, change));
                }
                Governed::AttackDespiteDefender(objects) if objects != Objects::This => {
                    out.extend(defender_openings(def, place));
                }
                _ => {}
            }
            if let Some(condition) = ability.condition() {
                out.extend(condition_openings(def, place, ability, condition));
            }
        }
    }
    out
}

/// A spell matching `spells` cast by player 0 and by player 1, and one matching nothing of it
/// cast by player 0. For a reduction of N, each spell has at least N + 1 generic mana in its
/// cost, so that a reduction one larger still has something to take away.
fn cost_openings(
    def: &'static CardDef,
    place: Place,
    spells: Filter,
    change: SpellCost,
) -> Vec<Opening> {
    let generic = match change {
        SpellCost::Less(n) => n.saturating_add(1),
        _ => 0,
    };
    let other = Filter::Not(Box::leak(Box::new(spells)));
    [
        (P0, spells, "a matching"),
        (P1, spells, "a matching"),
        (P0, other, "a nonmatching"),
    ]
    .into_iter()
    .filter_map(|(player, filter, words)| {
        let card = cost_partner(def, player, filter, generic)?;
        let mut out = Opening::new(def, place, format!("cast {words} spell"));
        out.own_turn(player);
        out.cast(def, player, card);
        // The payment is what differs. Resolving the spell could only hide it: a permanent
        // such as Mana Flare makes the final position stop counting tapped lands.
        out.stimuli.push(Stimulus::Hold);
        let cost = CARDS.get(card)?.front().cost;
        // Player 0's lands pay any generic mana; player 1 has a few lands of their own.
        let generic = if player == P1 { cost.generic } else { 0 };
        let lands = [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            names::WASTES,
        ];
        for (land, symbols) in lands.into_iter().zip(cost.symbols) {
            for _ in 0..symbols {
                out.permanent(player, land);
            }
        }
        for _ in 0..generic {
            out.permanent(player, names::ISLAND);
        }
        Some(out)
    })
    .collect()
}

/// The spell with the fewest abilities, then the cheapest, among the props first, that matches `filter` as `player` casts it, has at
/// least `generic` generic mana in its cost, and asks for nothing that could stop it being cast:
/// no X, cast condition, additional cost or Aura target.
fn cost_partner(
    def: &CardDef,
    player: vellum_card::Seat,
    filter: Filter,
    generic: u8,
) -> Option<&'static str> {
    let fits = |card: &&'static CardDef| {
        let face = card.front();
        card.name != def.name
            && !face.types.contains(Types::LAND)
            && face.cost.generic >= generic
            && face.cost.x == 0
            && face.cast_condition.is_none()
            && face.additional_cost.is_empty()
            && !face.subtypes.read(&Words::NONE).contains(Subtype::Aura)
            && matches(filter, card, player, Zone::Stack)
    };
    (props::ALL.iter().filter_map(|prop| CARDS.get(prop.card)))
        .chain(CARDS.cards().iter().copied())
        .filter(fits)
        .min_by_key(|card| (card.front().abilities.len(), card.front().cost.mana_value()))
        .map(|card| card.name)
}

/// A rule that lets a set of creatures other than its own permanent attack as though they
/// didn't have defender (`Governed::AttackDespiteDefender`, CR 702.3b): player 0 attacks with
/// two Walls of Stone, creatures with defender, beside them, one with a +1/+1 counter and one
/// without. A filter of modified creatures (CR 700.9) matches the first and not the second, so a
/// mutant that drops the waiver, or turns it into a restriction on blocking ("can't be blocked
/// except by two or more creatures"), leaves the matching Wall unable to attack.
fn defender_openings(def: &'static CardDef, place: Place) -> Option<Opening> {
    let mut out = open_recipe(def, place, Recipe::Attack(P0))?;
    let setup = &mut out.start.setup.players[P0.index()];
    let walls = [
        Permanent::new(names::WALL_OF_STONE).counters(CounterKind::PlusOne, 1),
        Permanent::new(names::WALL_OF_STONE),
    ];
    setup.permanents = Vec::leak([setup.permanents, &walls].concat());
    out.admit(def, names::WALL_OF_STONE);
    out.label = format!("{} with a modified and an unmodified defender", out.label);
    Some(out)
}

/// The permanents a condition counts, how it compares their number, and with what: "you
/// control seven or more lands", or its negation, "unless you control seven or more lands".
fn counted(condition: &Condition) -> Option<(Filter, Comparison, i32)> {
    match *condition {
        Condition::Not(inner) => counted(inner),
        Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            comparison,
            Amount::Fixed(n),
        ) => Some((*filter, comparison, i32::from(n))),
        _ => None,
    }
}

/// The cards a padded position adds, tried before the rest of the pool: plain permanents
/// whose own abilities change nothing about combat or costs.
fn plain_cards() -> impl Iterator<Item = &'static str> {
    let named = [
        names::CRAW_WURM,
        names::HILL_GIANT,
        names::BALDUVIAN_BEARS,
        names::WALL_OF_STONE,
        names::ORNITHOPTER,
    ];
    props::ALL.iter().map(|prop| prop.card).chain(named)
}

/// The recipes of `ability`, a rule that applies only under `condition`, from a position where
/// the permanents the condition counts number one past its threshold the other way: player 0's
/// own trimmed down, or a plain matching permanent added for them.
fn condition_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    condition: &Condition,
) -> Vec<Opening> {
    let Some((filter, comparison, threshold)) = counted(condition) else {
        return Vec::new();
    };
    let mut recipes = Vec::new();
    rule_and_layer_recipes(ability, place, &mut recipes);
    let counts = |permanents: &[Permanent], player| {
        permanents
            .iter()
            .filter(|p| {
                CARDS
                    .get(p.card)
                    .is_some_and(|card| matches(filter, card, player, Zone::Battlefield))
            })
            .count()
    };
    let addition = plain_cards()
        .chain(CARDS.cards().iter().map(|card| card.name))
        .filter(|&name| name != def.name)
        .find(|&name| {
            CARDS
                .get(name)
                .is_some_and(|card| matches(filter, card, P0, Zone::Battlefield))
        });
    let mut out = Vec::new();
    for recipe in recipes {
        let Some(mut opening) = open_recipe(def, place, recipe) else {
            continue;
        };
        let players = &mut opening.start.setup.players;
        let base = counts(players[0].permanents, P0) + counts(players[1].permanents, P1);
        let base = i32::try_from(base).unwrap_or(i32::MAX);
        let holds = comparison.holds(base, threshold);
        let Some(target) = [threshold - 1, threshold, threshold + 1]
            .into_iter()
            .filter(|&n| n >= 0 && comparison.holds(n, threshold) != holds)
            .min_by_key(|&n| (n - base).abs())
        else {
            continue;
        };
        let mut permanents = players[0].permanents.to_vec();
        if target < base {
            // Player 0's matching permanents, the card itself kept, from the last added on.
            let mut extra = base - target;
            for index in (0..permanents.len()).rev() {
                let card = permanents[index].card;
                if extra > 0
                    && card != def.name
                    && CARDS
                        .get(card)
                        .is_some_and(|c| matches(filter, c, P0, Zone::Battlefield))
                {
                    permanents.remove(index);
                    extra -= 1;
                }
            }
            if extra > 0 {
                continue;
            }
        } else {
            let Some(card) = addition else {
                continue;
            };
            for _ in base..target {
                permanents.push(Permanent::new(card));
            }
            opening.admit(def, card);
        }
        opening.start.setup.players[0].permanents = Vec::leak(permanents);
        opening.label = format!("{} with {target} counted permanents", opening.label);
        out.push(opening);
    }
    out
}
