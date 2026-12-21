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
    Ability, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, CounterKind, Effect,
    Filter, Governed, Objects, Seat, SpellCost, Subject, Subtype, TriggerEvent, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};

use super::opening::{cast_partner, matches, source_name};
use super::{Opening, Recipe, open_recipe, rule_and_layer_recipes};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{CARDS, names, props};

/// The openings of every rule of `def`'s on the battlefield (and spell/Aura rules from hand)
/// that the module comment lists.
pub(in crate::derive) fn rule_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        if place == Place::Hand {
            out.extend(hand_rule_openings(def, place));
            continue;
        }
        let Place::Battlefield(face) = place else {
            continue;
        };
        for (ability_index, ability) in def.face(face).abilities.iter().enumerate() {
            let is_activated = ability.kind() == AbilityKind::Activated;
            let index = u8::try_from(ability_index).unwrap_or(u8::MAX);
            if let Some(rule) = ability.rule() {
                match rule.what {
                    Governed::SpellCosts { spells, change } => {
                        out.extend(cost_openings(def, place, spells, change));
                    }
                    Governed::AttackDespiteDefender(objects) if objects != Objects::This => {
                        out.extend(defender_openings(def, place));
                    }
                    Governed::SpellCap { spells, limit } => {
                        out.extend(spell_cap_openings(def, place, spells, limit));
                    }
                    Governed::MustAttack(objects) if objects != Objects::AttachedTo => {
                        out.extend(open_recipe(def, place, Recipe::Attack(P0)));
                    }
                    Governed::Alone { .. } => {
                        out.extend(open_recipe(def, place, Recipe::Attack(P0)));
                        out.extend(open_recipe(def, place, Recipe::Attack(P1)));
                    }
                    Governed::BeBlocked(_) => {
                        out.extend(unblockable_attack(def, place, None, None));
                    }
                    _ => {}
                }
                if let Some(condition) = ability.condition() {
                    out.extend(condition_openings(def, place, ability, condition));
                }
            }
            if grants_unblockable(ability) {
                if is_activated {
                    out.extend(activated_unblockable(def, place, ability, index));
                } else if let Some(trigger) = ability.trigger() {
                    out.extend(triggered_unblockable(def, place, trigger));
                }
            }
        }
    }
    out
}

/// Rule openings that start with `def` in hand: Auras with `MustAttack(AttachedTo)` and spells
/// that grant `Governed::BeBlocked` for the turn.
fn hand_rule_openings(def: &'static CardDef, place: Place) -> Vec<Opening> {
    let mut out = Vec::new();
    for ability in def.front().abilities {
        if let Some(rule) = ability.rule()
            && matches!(rule.what, Governed::MustAttack(Objects::AttachedTo))
        {
            out.extend(open_recipe(def, place, Recipe::EnchantThenAttack(P0)));
        }
        if ability.kind() == AbilityKind::Spell && grants_unblockable(ability) {
            let attacker = unblockable_attacker(def, ability);
            let mut setup_stimuli = vec![Stimulus::Try(Action::cast(P0, def.name))];
            if let Some(card) = attacker {
                setup_stimuli.push(Stimulus::Aim(Action::choose(
                    P0,
                    vellum_engine::DecisionKind::Target,
                    card,
                )));
            }
            out.extend(unblockable_attack(
                def,
                place,
                attacker,
                Some(setup_stimuli),
            ));
        }
    }
    out
}

/// Whether `ability`'s effect contains an `Effect::ChangeRule` granting `Governed::BeBlocked`.
fn grants_unblockable(ability: &Ability) -> bool {
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    effect.any(&|instruction| {
        matches!(
            instruction,
            Effect::ChangeRule { rule, .. } if matches!(rule.what, Governed::BeBlocked(_))
        )
    })
}

/// A creature for player 0 that matches the first target filter of `ability`, if it targets a
/// permanent.
fn unblockable_attacker(def: &CardDef, ability: &Ability) -> Option<&'static str> {
    let spec = ability.targets().first()?;
    if !matches!(
        spec.kind,
        vellum_card::TargetKind::Permanent
            | vellum_card::TargetKind::PermanentOrPlayer
            | vellum_card::TargetKind::SpellOrPermanent
    ) {
        return None;
    }
    if def.front().types.contains(Types::CREATURE)
        && !spec.other
        && matches(spec.filter, def, P0, Zone::Battlefield)
    {
        return Some(def.name);
    }
    plain_cards()
        .chain(CARDS.cards().iter().map(|card| card.name))
        .filter(|&name| name != def.name)
        .find(|&name| {
            CARDS.get(name).is_some_and(|card| {
                card.front().types.contains(Types::CREATURE)
                    && matches(spec.filter, card, P0, Zone::Battlefield)
            })
        })
}

/// Attack into two distinct untapped fliers (`Geist of the Moors` on P1's usual board plus
/// `Wind Drake`) so `Governed::BeBlocked` differs from `BlockedBy::AtLeast(2)` (menace).
fn unblockable_attack(
    def: &'static CardDef,
    place: Place,
    attacker: Option<&'static str>,
    before: Option<Vec<Stimulus>>,
) -> Option<Opening> {
    let mut out = open_recipe(def, place, Recipe::Attack(P0))?;
    out.permanent(P1, names::WIND_DRAKE);
    out.admit(def, names::WIND_DRAKE);
    if let Some(card) = attacker
        && card != def.name
        && !out.start.setup.players[P0.index()]
            .permanents
            .iter()
            .any(|p| p.card == card)
    {
        out.permanent(P0, card);
        out.admit(def, card);
    }
    if let Some(mut stimuli) = before {
        stimuli.extend(out.stimuli);
        out.stimuli = stimuli;
    }
    out.label = format!("{} into two blockers", out.label);
    Some(out)
}

fn activated_unblockable(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
) -> Option<Opening> {
    let attacker = unblockable_attacker(def, ability);
    let mut stimuli = vec![Stimulus::Try(Action::activate(
        P0,
        source_name(def, place),
        index,
    ))];
    if let Some(card) = attacker {
        stimuli.push(Stimulus::Aim(Action::choose(
            P0,
            vellum_engine::DecisionKind::Target,
            card,
        )));
    }
    unblockable_attack(def, place, attacker, Some(stimuli))
}

fn triggered_unblockable(
    def: &'static CardDef,
    place: Place,
    trigger: &vellum_card::Trigger,
) -> Option<Opening> {
    if trigger.event != TriggerEvent::Enters {
        return None;
    }
    let (Subject::ThisOr(filter) | Subject::A(filter) | Subject::Another(filter)) = trigger.subject
    else {
        return None;
    };
    let card = cast_partner(def, P0, filter, Zone::Battlefield)?;
    let mut out = unblockable_attack(def, place, None, None)?;
    out.hand(P0, card);
    out.admit(def, card);
    let mut stimuli = vec![Stimulus::Try(Action::cast(P0, card))];
    stimuli.extend(out.stimuli);
    out.stimuli = stimuli;
    out.label = format!("trigger unblockable with {card} and attack into two blockers");
    Some(out)
}

/// Add basic lands to `player` to pay `copies` casts of `card`.
fn add_lands_for(out: &mut Opening, player: Seat, card: &'static str, copies: usize) {
    let Some(cost) = CARDS.get(card).map(|c| c.front().cost) else {
        return;
    };
    let lands = [
        names::PLAINS,
        names::ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::FOREST,
        names::WASTES,
    ];
    for _ in 0..copies {
        for (land, symbols) in lands.into_iter().zip(cost.symbols) {
            for _ in 0..symbols {
                out.permanent(player, land);
            }
        }
        let generic = if player == P1 || copies > 1 {
            cost.generic
        } else {
            0
        };
        for _ in 0..generic {
            out.permanent(player, names::ISLAND);
        }
    }
}

/// Exercise `Governed::SpellCap { spells, limit }` for both players: cast `limit` matching
/// spells and assert the next copy in hand cannot be cast (distinguishing `limit - 1`,
/// `limit + 1`, and `RulePlayers`). For a filtered cap, also cast `limit + 1` nonmatching
/// spells for P0.
fn spell_cap_openings(
    def: &'static CardDef,
    place: Place,
    spells: Filter,
    limit: u8,
) -> Vec<Opening> {
    let copies = usize::from(limit) + 1;
    let mut out = Vec::new();
    for player in [P0, P1] {
        let Some(card) = cost_partner(def, player, spells, 0) else {
            continue;
        };
        let mut opening = Opening::new(def, place, format!("hit spell cap as {player}"));
        opening.own_turn(player);
        let hand = &mut opening.start.setup.players[player.index()].hand;
        let mut cards = hand.to_vec();
        cards.resize(cards.len() + copies, card);
        *hand = Vec::leak(cards);
        opening.admit(def, card);
        add_lands_for(&mut opening, player, card, copies);
        for _ in 0..limit {
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(player, card)));
        }
        opening
            .stimuli
            .push(Stimulus::Act(Action::assert(Assertion::CastAvailable {
                player,
                zone: Zone::Hand,
                card,
                available: false,
            })));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if spells != Filter::Any {
        let other = Filter::Not(Box::leak(Box::new(spells)));
        if let Some(card) = cost_partner(def, P0, other, 0) {
            let mut opening = Opening::new(def, place, "cast past spell cap with nonmatching");
            let hand = &mut opening.start.setup.players[P0.index()].hand;
            let mut cards = hand.to_vec();
            cards.resize(cards.len() + copies, card);
            *hand = Vec::leak(cards);
            opening.admit(def, card);
            add_lands_for(&mut opening, P0, card, copies);
            for _ in 0..copies {
                opening.stimuli.push(Stimulus::Try(Action::cast(P0, card)));
            }
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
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
