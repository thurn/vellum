//! Openings for hidden/required choices, general search filters, storm copy targets,
//! mentor target filters, and static land-count attack conditions.

use std::cell::Cell;

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, Effect, FaceIx, Filter,
    Node, Objects, Players, Stat, StatValue, Subject, TargetKind, TriggerEvent, Types,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};

use super::has_effect;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    choice_visibility_openings(def, out);
    choice_optional_openings(def, out);
    search_filter_openings(def, out);
    storm_copy_openings(def, out);
    mentor_openings(def, out);
    static_land_count_openings(def, out);
}

/// Evaluate whether `card`'s front face statically matches a printed-characteristic `filter`
/// (types, subtypes, historic, mana value, `All`, `AnyOf`, `Not`).
fn card_matches_filter(card: &CardDef, filter: Filter) -> bool {
    let front = card.front();
    match filter {
        Filter::Any => true,
        Filter::Types(types) => front.types.intersects(types),
        Filter::Historic => Filter::is_historic(front.types, front.supertypes, || {
            (front.subtypes.read(&Words::NONE)).contains(vellum_card::Subtype::Saga)
        }),
        Filter::SubtypeWord(word) => front
            .subtypes
            .read(&Words::NONE)
            .contains(word.read(&Words::NONE)),
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(n),
        } => {
            let mv = i16::from(front.cost.mana_value());
            let target = i16::from(n);
            match cmp {
                Comparison::AtLeast => mv >= target,
                Comparison::AtMost => mv <= target,
                Comparison::Equal => mv == target,
                Comparison::LessThan => mv < target,
                Comparison::MoreThan => mv > target,
                Comparison::Prime => Comparison::Prime.holds(mv.into(), 0),
            }
        }
        Filter::Not(inner) => !card_matches_filter(card, *inner),
        Filter::All(parts) => parts.iter().all(|&p| card_matches_filter(card, p)),
        Filter::AnyOf(parts) => parts.iter().any(|&p| card_matches_filter(card, p)),
        _ => false,
    }
}

fn find_card_matching(def: &CardDef, filter: Filter) -> Option<&'static str> {
    crate::derive::partner_cards()
        .iter()
        .copied()
        .find(|c| c.name != def.name && c.faces.len() == 1 && card_matches_filter(c, filter))
        .map(|c| c.name)
}

/// Put a matching card in player 0's hand for `Effect::Choose { optional: true, hidden: true }`
/// from `You`'s hand so `hidden: true` asks `ChooseUpTo` while `hidden: false` asks `YesNo`,
/// killing `ChoiceVisibility` under `Seen::ByOracles`.
fn choice_visibility_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let hidden_hand_filter = |ability: &Ability| -> Option<Filter> {
        let found = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Choose {
                    player: Players::You,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: Players::You,
                            filter,
                        },
                    optional: true,
                    hidden: true,
                    ..
                } = *e
                {
                    found.set(Some(filter));
                    return true;
                }
                false
            });
        }
        found.get()
    };

    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            let Some(filter) = hidden_hand_filter(ability) else {
                continue;
            };
            let Some(card) = find_card_matching(def, filter) else {
                continue;
            };
            if ability.kind() == AbilityKind::Activated
                && ability.zones().contains(Zone::Battlefield)
                && let Ok(index) = u8::try_from(i)
            {
                let mut opening = Opening::new(
                    def,
                    place,
                    format!("activate ability {index} with matching card in hand"),
                );
                opening.hand(P0, card);
                opening.admit(def, card);
                opening.stimuli.extend([
                    Stimulus::Try(Action::activate(P0, source, index)),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.event, TriggerEvent::DealsDamage { .. })
                    && matches!(t.subject, Subject::This | Subject::ThisOr(_))
            }) {
                let mut opening = Opening::new(
                    def,
                    place,
                    "deal unblocked combat damage with matching card in hand",
                );
                // Clear opponent's creatures so the attacker deals combat damage to P1.
                let theirs = &mut opening.start.setup.players[P1.index()];
                theirs.permanents = Vec::leak(
                    theirs
                        .permanents
                        .iter()
                        .copied()
                        .filter(|p| {
                            !CARDS
                                .get(p.card)
                                .is_some_and(|c| c.face(p.face).types.contains(Types::CREATURE))
                        })
                        .collect(),
                );
                opening.hand(P0, card);
                opening.admit(def, card);
                opening.stimuli.extend([
                    Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
                    Stimulus::Keep,
                ]);
                out.push(opening);
            }
        }
    }
}

/// Put exactly one matching card in the opponent's hand for a required (`optional: false`)
/// hand choice so the real card auto-picks it without prompting while the `optional: true`
/// mutant pauses for a `YesNo` decision, killing `ChoiceOptional` under `Seen::ByOracles`.
fn choice_optional_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let required_opponent_hand_filter = |ability: &Ability| -> Option<Filter> {
        let found = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Choose {
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: Players::Target(_) | Players::EachOpponent,
                            filter,
                        },
                    optional: false,
                    hidden: false,
                    ..
                } = *e
                {
                    found.set(Some(filter));
                    return true;
                }
                false
            });
        }
        found.get()
    };

    for ability in def.front().abilities {
        let Some(filter) = required_opponent_hand_filter(ability) else {
            continue;
        };
        let is_cast = ability.kind() == AbilityKind::Spell
            || ability.trigger().is_some_and(|t| {
                t.event == TriggerEvent::Enters
                    && matches!(t.subject, Subject::This | Subject::ThisOr(_))
            });
        if !is_cast {
            continue;
        }
        let Some(card) = find_card_matching(def, filter) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            Place::Hand,
            "cast with exactly one matching card in opponent's hand",
        );
        opening.start.setup.players[P1.index()].hand = Vec::leak(vec![card, names::ISLAND]);
        opening.admit(def, card);
        opening.cast(def, P0, def.name);
        if ability
            .targets()
            .iter()
            .any(|t| t.kind == TargetKind::Player)
        {
            opening.stimuli.push(Stimulus::Aim(Action::answer(
                P0,
                DecisionKind::Target,
                Pick::Player { player: P1 },
            )));
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Put matching cards (and in a second opening, only near-miss cards) in player 0's library
/// for `Effect::Search` with a compound or stat filter, killing `SearchFilter` mutants under
/// `Seen::ByOracles`.
fn search_filter_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let find_search_filter = |ability: &Ability| -> Option<Filter> {
        let found = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Search { filter, .. } = *e
                    && filter != Filter::Any
                {
                    let mut has_subtype_word = false;
                    filter.walk(&mut |node| {
                        if matches!(node, Node::Filter(Filter::SubtypeWord(_))) {
                            has_subtype_word = true;
                        }
                    });
                    if !has_subtype_word {
                        found.set(Some(filter));
                        return true;
                    }
                }
                false
            });
        }
        found.get()
    };

    for ability in def.front().abilities {
        let is_cast = ability.kind() == AbilityKind::Spell
            || ability.trigger().is_some_and(|t| {
                t.event == TriggerEvent::Enters
                    && matches!(t.subject, Subject::This | Subject::ThisOr(_))
            });
        if !is_cast {
            continue;
        }
        let Some(filter) = find_search_filter(ability) else {
            continue;
        };
        let Some(matching) = find_card_matching(def, filter) else {
            continue;
        };

        // 1. Library has two matching cards so the search finds one and rejects stricter mutants.
        let mut hit = Opening::new(def, Place::Hand, "cast with matching cards in library");
        let setup = &mut hit.start.setup.players[P0.index()];
        setup.library = Vec::leak([&[matching, matching], setup.library].concat());
        hit.admit(def, matching);
        hit.stimuli
            .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
        out.push(hit);

        // 2. For `Filter::All`, build a library with only near-misses (each failing one clause)
        // so relaxing any clause of the filter finds a card instead of failing to find.
        if let Filter::All(parts) = filter {
            let mut near_misses = Vec::new();
            for (skip, _) in parts.iter().enumerate() {
                if let Some(card) = crate::derive::partner_cards().iter().copied().find(|c| {
                    c.name != def.name
                        && c.faces.len() == 1
                        && !card_matches_filter(c, parts[skip])
                        && parts
                            .iter()
                            .enumerate()
                            .all(|(j, &p)| j == skip || card_matches_filter(c, p))
                }) && !near_misses.contains(&card.name)
                {
                    near_misses.push(card.name);
                }
            }
            if !near_misses.is_empty() {
                let mut miss = Opening::new(
                    def,
                    Place::Hand,
                    "cast with only near-miss cards in library",
                );
                let mut lib = near_misses.clone();
                lib.push(names::ISLAND);
                miss.start.setup.players[P0.index()].library = Vec::leak(lib);
                for card in near_misses {
                    miss.admit(def, card);
                }
                miss.stimuli
                    .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
                out.push(miss);
            }
        }
    }
}

/// Cast a cheap prior spell before casting a targeted storm spell so the storm copy is created
/// and the runner explores choosing a new target for the copy, killing `CopyTargets`.
fn storm_copy_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    let has_storm = front.abilities.iter().any(|a| {
        has_effect(a, &|e| {
            matches!(
                e,
                Effect::CopySpell {
                    spells: Objects::This,
                    count: Amount::SpellsCastBefore,
                    new_targets: true,
                    ..
                }
            )
        })
    });
    let has_targets = front
        .abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Spell && !a.targets().is_empty());
    if !has_storm || !has_targets || def.name == names::LEONIN_SCIMITAR {
        return;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast a prior spell then cast with storm");
    opening.cast(def, P0, names::LEONIN_SCIMITAR);
    opening.cast(def, P0, def.name);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Put a 0-power creature and a 2-power creature beside a creature with mentor and attack so
/// mentor has both a legal lesser-power target and a non-matching attacking creature.
fn mentor_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if !def.front().abilities.iter().any(Ability::is_mentor) {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Battlefield(FaceIx::FRONT),
        "attack with mentor beside a 0-power and 2-power creature",
    );
    opening.permanent(P0, props::COLORLESS_CREATURE.card);
    opening.permanent(P0, props::VANILLA.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Exercise static land-count attack restrictions (such as "can't attack or block unless you
/// control seven or more lands") at the exact threshold `n` and at `n - 1`.
fn static_land_count_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let threshold = Cell::new(None);
    for ability in def.front().abilities {
        if ability.kind() != AbilityKind::Static {
            continue;
        }
        let Some(cond) = ability.condition() else {
            continue;
        };
        cond.any(&|c| {
            if let Condition::Compare(
                Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                Comparison::AtLeast,
                Amount::Fixed(n),
            ) = *c
                && n >= 2
            {
                let (mut land, mut yours) = (false, false);
                filter.walk(&mut |node| match node {
                    Node::Filter(Filter::Types(t)) if t.contains(Types::LAND) => land = true,
                    Node::Filter(Filter::Whose(
                        Players::You | Players::YouAnd(Players::EachTeammate),
                    )) => yours = true,
                    _ => {}
                });
                if land && yours {
                    threshold.set(Some(n));
                    return true;
                }
            }
            false
        });
    }
    let Some(n) = threshold.get() else {
        return;
    };
    for count in [n, n - 1] {
        let mut opening = Opening::new(
            def,
            Place::Battlefield(FaceIx::FRONT),
            format!("attack with {count} lands for land-count condition"),
        );
        let lands = vec![Permanent::new(names::PLAINS); usize::from(count)];
        opening.fund(def, &lands);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}
