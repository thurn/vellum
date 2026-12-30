//! Openings and positions for a card that nothing else could play: a card in a graveyard for its
//! target or its count, several objects for a target that takes more than one, lands for its
//! hybrid mana, permanents for a condition on casting it, a spell for it to answer, a spell that
//! resolved this turn, two blocking creatures, a creature that was dealt damage this turn or
//! dealt damage this turn, a blue instant to counter, a spell cast from a graveyard to counter,
//! the nth spell cast in a turn to counter, a card in exile to target, and a card in hand to reveal
//! for a cost. A spell that waits for an opponent's upkeep to end is cast after it. Some also provide a face-down target, a creature that damaged the player, or
//! distinct permanents to draft from exile.
//! Only a card with no scenario yet gets
//! these, so no other card's scenario numbers move.

use std::collections::BTreeSet;

use vellum_card::{
    AbilityKind, Amount, CardDef, Comparison, Condition, CostAction, CostPart, Filter, Node,
    Objects, Players, Seat, Span, Stat, StatValue, Tally, TargetKind, TargetSpec, TurnPoint,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};

use super::opening::{Opening, matches};
use super::{CombatAction, Recipe, open_recipe, stack};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners, printed, start};
use crate::{CARDS, names, props};

mod permanents;

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = stack::aimed::openings(def);
    out.extend(resolved_this_turn(def));
    out.extend(after_a_death(def));
    out.extend(two_blockers(def));
    out.extend(blocked_this_turn(def));
    out.extend(damaged_this_turn(def));
    out.extend(damage_dealer_sacrificed(def));
    out.extend(damage_dealer_targeted(def));
    out.extend(power_at_least_life_target(def));
    out.extend(blue_instant_to_answer(def));
    out.extend(flashback_spell_to_answer(def));
    out.extend(numbered_spell_to_answer(def));
    out.extend(exiled_card_target(def));
    out.extend(card_to_reveal(def));
    out.extend(after_early_turns(def));
    out.extend(after_entry(def));
    out.extend(after_their_upkeep(def));
    out.extend(permanents::face_down_target(def));
    out.extend(permanents::damaged_player_target(def));
    out.extend(permanents::draft_exiled(def));
    out
}

/// The starting position with a card in a graveyard for each filter of cards there that `def`
/// targets or counts, as many objects as each of its targets takes, a land for each hybrid
/// symbol of its cost, and the permanents that a condition on casting it asks for. `None` when it needs none of these.
pub(in crate::derive) fn position(def: &'static CardDef, place: Place) -> Option<Scenario> {
    if !matches!(place, Place::Hand | Place::Graveyard) {
        return None;
    }
    let mut opening = Opening::new(def, place, "");
    opening.start = start(def, place, None);
    let mut filters: Vec<Filter> = (def.front().abilities.iter())
        .flat_map(vellum_card::Ability::targets)
        .filter(|spec| spec.kind == TargetKind::GraveyardCard)
        .map(|spec| spec.filter)
        .collect();
    def.walk(&mut |node| {
        if let Node::Objects(Objects::InZoneOf {
            zone: Zone::Graveyard,
            filter,
            ..
        }) = node
        {
            filters.push(*filter);
        }
    });
    let mut changed = false;
    for filter in filters {
        changed |= opening.graveyard_target(def, filter)
            || counted_graveyard_target(&mut opening, def, filter);
    }
    for spec in (def.front().abilities.iter()).flat_map(vellum_card::Ability::targets) {
        changed |= several_targets(&mut opening, def, spec);
    }
    for (colors, count) in def.front().cost.hybrid.pairs() {
        let land = [
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
        ][colors.trailing_zeros() as usize];
        for _ in 0..count {
            opening.permanent(P0, land);
            changed = true;
        }
    }
    changed |= permanents_to_cast(&mut opening, def);
    changed.then_some(opening.start)
}

/// A permanent in the initial setup has no entry event. Cast a free creature so a
/// spell that checks when its target entered can see it enter this turn.
fn after_entry(def: &'static CardDef) -> Option<Opening> {
    let mut recent = false;
    for spec in def.front().spell_ability()?.targets() {
        spec.filter.walk(&mut |node| {
            recent |= matches!(node, Node::Filter(Filter::EnteredSinceYourLastTurnEnded));
        });
    }
    if !recent {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "target a creature that just entered");
    opening.cast(def, P0, names::ORNITHOPTER);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell that cannot be cast during player 0's earliest turns (such as Serra Avenger's
/// "You can't cast this spell during your first, second, or third turns"): start on player 0's
/// first legal turn and cast it.
fn after_early_turns(def: &'static CardDef) -> Option<Opening> {
    let condition = def.front().cast_condition?;
    let mut after = 0u8;
    condition.walk(&mut |node| {
        if let Node::Condition(Condition::TurnsBegun(Players::You, Comparison::AtMost, n)) = node {
            after = after.max(*n);
        }
    });
    if after == 0 {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast after the early turns");
    let turn = u16::from(after) * 2 + 1;
    opening.start = opening.start.at(turn, P0, TurnStep::PrecombatMain);
    opening.stimuli = vec![Stimulus::Try(Action::cast(P0, def.name))];
    Some(opening)
}

/// For a spell that can be cast only on an opponent's turn once a step of its beginning phase has
/// ended (such as Reset's "only during an opponent's turn after their upkeep step"): play on from
/// your main phase to theirs, and cast it when they pass priority. The game has to begin their
/// upkeep itself, as an oracle counts no upkeep that a game is set up in or after.
fn after_their_upkeep(def: &'static CardDef) -> Option<Opening> {
    let condition = def.front().cast_condition?;
    let waits = condition.any(&|c| {
        matches!(
            c,
            Condition::During {
                turn: Some(Players::EachOpponent),
                point: TurnPoint::AfterStep(TurnStep::Upkeep | TurnStep::Draw),
            }
        )
    });
    if !waits {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast after their upkeep");
    opening.stimuli = vec![
        Stimulus::PassUntil(LAST_TURN, TurnStep::PrecombatMain),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
    ];
    Some(opening)
}

/// A card whose mana value is compared with a count in your graveyard can itself
/// contribute to the count. Try each prop in that graveyard before testing the limit.
fn counted_graveyard_target(opening: &mut Opening, def: &CardDef, filter: Filter) -> bool {
    let mut limit = None;
    filter.walk(&mut |node| {
        if let Node::Filter(&part) = node
            && let Filter::Stat {
                stat: Stat::ManaValue,
                cmp,
                value: StatValue::Amount(amount),
            } = part
            && let Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: counted,
            }) = *amount
        {
            limit = Some((part, cmp, counted));
        }
    });
    let Some((limit, cmp, counted)) = limit else {
        return false;
    };
    let setup = &mut opening.start.setup.players[P0.index()];
    let counts = |card: &CardDef| matches(counted, card, P0, Zone::Graveyard);
    let have = setup
        .graveyard
        .iter()
        .filter_map(|name| CARDS.get(name))
        .filter(|card| counts(card))
        .count();
    let fits = |card: &CardDef| {
        let permanent = Permanent::new(card.name);
        partners::matches(filter, P0, &|part| {
            if part == limit {
                let count = have + usize::from(counts(card));
                Some(cmp.holds_wide(
                    i64::from(card.front().cost.mana_value()),
                    i64::try_from(count).ok()?,
                ))
            } else {
                printed(part, permanent, card.front(), Zone::Graveyard)
            }
        }) == Some(true)
    };
    let target = props::ALL
        .iter()
        .filter_map(|prop| CARDS.get(prop.card))
        .filter(|card| card.name != def.name && fits(card))
        .max_by_key(|card| card.front().cost.mana_value());
    let Some(card) = target else {
        return false;
    };
    setup.graveyard = Vec::leak([setup.graveyard, &[card.name]].concat());
    true
}

/// Adds permanents of player 0's to `opening` until there are as many as `def` can be cast with, as
/// "Cast this spell only if you control two or more Vampires" asks for, each with a name of its
/// own. Whether it added one.
fn permanents_to_cast(opening: &mut Opening, def: &'static CardDef) -> bool {
    let Some(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        Comparison::AtLeast,
        Amount::Fixed(least),
    )) = def.front().cast_condition
    else {
        return false;
    };
    let mut changed = false;
    for _ in 0..least {
        let setup = &opening.start.setup.players;
        let used: Vec<&str> = (setup.iter().flat_map(|player| player.permanents))
            .map(|permanent| permanent.card)
            .collect();
        let found = partners::candidate(def, filter, &|name: &str| used.contains(&name));
        let Some((P0, permanent)) = found.filter(|(_, permanent)| !permanent.token) else {
            break;
        };
        opening.permanent(P0, permanent.card);
        opening.admit(def, permanent.card);
        changed = true;
    }
    changed
}

/// Adds objects to `opening` until `spec`, which takes several, has as many candidates as it
/// takes, each with a name of its own, as "Destroy six target creatures" needs six. Whether it
/// added one.
fn several_targets(opening: &mut Opening, def: &'static CardDef, spec: &TargetSpec) -> bool {
    let zone = match spec.kind {
        TargetKind::Permanent => Zone::Battlefield,
        TargetKind::GraveyardCard => Zone::Graveyard,
        _ => return false,
    };
    if spec.count < 2 {
        return false;
    }
    let accepted = |seat: Seat, permanent: Permanent| {
        CARDS.get(permanent.card).is_some_and(|card| {
            partners::matches(spec.filter, seat, &|part| {
                printed(part, permanent, card.front(), zone)
            }) == Some(true)
        })
    };
    let mut changed = false;
    loop {
        let players = &opening.start.setup.players;
        let in_zone = [P0, P1].map(|seat| {
            let setup = players[seat.index()];
            if zone == Zone::Battlefield {
                setup.permanents.to_vec()
            } else {
                setup.graveyard.iter().map(|&c| Permanent::new(c)).collect()
            }
        });
        let used: Vec<&str> = (in_zone.iter().flatten()).map(|p| p.card).collect();
        let is_used = |name: &str| used.contains(&name);
        let candidates: BTreeSet<&str> = [P0, P1]
            .into_iter()
            .flat_map(|seat| in_zone[seat.index()].iter().map(move |&p| (seat, p)))
            .filter(|&(seat, permanent)| accepted(seat, permanent))
            .map(|(_, permanent)| permanent.card)
            .collect();
        if candidates.len() >= usize::from(spec.count) {
            return changed;
        }
        if zone == Zone::Battlefield {
            let Some((seat, permanent)) = partners::candidate(def, spec.filter, &is_used) else {
                return changed;
            };
            let setup = &mut opening.start.setup.players[seat.index()];
            setup.permanents = Vec::leak([setup.permanents, &[permanent]].concat());
            opening.admit(def, permanent.card);
        } else {
            let Some((seat, card)) =
                partners::pick_unused_graveyard_target(def, spec.filter, &is_used)
            else {
                return changed;
            };
            let setup = &mut opening.start.setup.players[seat.index()];
            setup.graveyard = Vec::leak([setup.graveyard, &[card]].concat());
            opening.admit(def, card);
        }
        changed = true;
    }
}

/// Player 0 casts an Arcane spell that draws a card, and may splice the card onto it (see CR
/// 702.47a), the only way to use one with no mana cost.
pub(in crate::derive) fn spliced(def: &'static CardDef) -> Option<Opening> {
    let arcane = names::REACH_THROUGH_MISTS;
    let splices = (def.front().abilities.iter()).any(|a| a.splice().is_some());
    if !splices || def.name == arcane {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "splice onto an Arcane spell");
    // A spliced card's targets must be legal for it to be spliced (see CR 702.47b).
    if let Some(spell) = def.front().spell_ability() {
        let targets = spell.targets();
        if targets
            .iter()
            .any(|spec| spec.kind == TargetKind::Permanent)
        {
            opening.permanent(P0, props::GREEN_CREATURE.card);
        }
        for target in targets {
            if target.kind == TargetKind::GraveyardCard {
                opening.graveyard_target(def, target.filter);
            }
        }
    }
    opening.cast(def, P0, arcane);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// For a spell that targets a card put into a graveyard this turn, which no starting position
/// holds: player 0 casts Lightning Bolt at player 1, then casts this spell at the Bolt.
fn resolved_this_turn(def: &'static CardDef) -> Option<Opening> {
    let bolt = CARDS.get(names::LIGHTNING_BOLT)?;
    let takes_bolt = |filter: Filter| {
        let Filter::All(parts) = filter else {
            return false;
        };
        parts.iter().any(|part| {
            matches!(
                part,
                Filter::PutIntoGraveyardThisTurn {
                    from: None | Some(Zone::Stack)
                }
            )
        }) && (parts.iter())
            .filter(|part| {
                !matches!(
                    part,
                    Filter::PutIntoGraveyardThisTurn {
                        from: None | Some(Zone::Stack)
                    }
                )
            })
            .all(|&part| matches(part, bolt, P0, Zone::Graveyard))
    };
    let wanted = (def.front().abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| spec.kind == TargetKind::GraveyardCard && takes_bolt(spec.filter));
    if !wanted {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast at a spell that resolved this turn");
    opening.permanent(P0, names::MOUNTAIN);
    opening.cast(def, P0, names::LIGHTNING_BOLT);
    opening.stimuli.extend([
        Stimulus::Aim(Action::answer(
            P0,
            DecisionKind::Target,
            Pick::Player { player: P1 },
        )),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// Let the opponent block an attacker that meets the spell's history filter.
/// The block has been recorded by the time players get priority to cast the spell.
fn blocked_this_turn(def: &'static CardDef) -> Option<Opening> {
    let mut matching = None;
    for spec in def.front().spell_ability()?.targets() {
        if spec.kind == TargetKind::Permanent {
            spec.filter.walk(&mut |node| {
                if let Node::Filter(Filter::BlockedOrBlockedByMatchingThisTurn(filter)) = node {
                    matching = Some(**filter);
                } else if let Node::Filter(Filter::BlockedThisTurn) = node {
                    matching = Some(Filter::Types(vellum_card::Types::CREATURE));
                }
            });
        }
    }
    let attacker = partners::attacker(def, P0, matching?, &|_| false)?;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast after a matching creature is blocked",
    );
    opening.permanent(P0, attacker.card);
    opening.admit(def, attacker.card);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// For a spell that may be cast only once a creature has died this turn, which no starting
/// position has seen: player 0 destroys their own creature with Get Lost, then casts this spell.
fn after_a_death(def: &'static CardDef) -> Option<Opening> {
    let needs_death = def.front().cast_condition?.any(&|condition| {
        matches!(
            *condition,
            Condition::Compare(Amount::Tally(_, Tally::CreaturesDied, Span::ThisTurn), ..)
        )
    });
    if !needs_death {
        return None;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast after a creature died this turn");
    opening.cast(def, P0, names::GET_LOST);
    opening.aim(P0, props::FLIER.card);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell with two targets that must be blocking: two creatures block one attacker. With
/// one possible blocker the spell can't be cast.
fn two_blockers(def: &'static CardDef) -> Vec<Opening> {
    let blocking = |ability: &vellum_card::Ability| {
        let count = ability.targets().iter().filter(|spec| {
            let mut found = false;
            spec.filter.walk(&mut |node| {
                found |= matches!(
                    node,
                    Node::Filter(Filter::Blocking | Filter::InCombatWith(..))
                );
            });
            found
        });
        ability.kind() == AbilityKind::Spell && count.count() == 2
    };
    if !def.front().abilities.iter().any(blocking) {
        return Vec::new();
    }
    let recipe = Recipe::TargetAttacker {
        attacker: P0,
        action: CombatAction::Cast,
        step: TurnStep::DeclareBlockers,
        through_damage: false,
    };
    let Some(mut both) = open_recipe(def, Place::Hand, recipe) else {
        return Vec::new();
    };
    "cast on two blockers".clone_into(&mut both.label);
    both.permanent(P1, props::GREEN_CREATURE.card);
    both.permanent(P1, props::GREEN_WHITE_CREATURE.card);
    let Some(mut alone) = open_recipe(def, Place::Hand, recipe) else {
        return Vec::new();
    };
    "no cast on a lone blocker".clone_into(&mut alone.label);
    alone.stimuli.pop();
    alone.stimuli.extend([
        Stimulus::Try(Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: def.name,
            available: false,
        })),
        Stimulus::Keep,
    ]);
    vec![both, alone]
}

/// For a spell that targets a creature that was dealt damage this turn, which no starting
/// position holds: player 0 deals 3 damage to a 0/8 creature of player 1's with Lightning Bolt,
/// then casts this spell. The creature survives the Bolt, and no other creature is a target.
fn damaged_this_turn(def: &'static CardDef) -> Option<Opening> {
    let wanted = (def.front().abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| {
            let mut damaged = false;
            spec.filter.walk(&mut |node| {
                damaged |= matches!(node, Node::Filter(Filter::DealtDamageThisTurn));
            });
            matches!(
                spec.kind,
                TargetKind::Permanent | TargetKind::DamagedPermanentOrPlayer
            ) && damaged
        });
    if !wanted {
        return None;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast at a creature Lightning Bolt damaged",
    );
    opening.permanent(P0, names::MOUNTAIN);
    opening.permanent(P1, names::WALL_OF_STONE);
    opening.admit(def, names::WALL_OF_STONE);
    opening.cast(def, P0, names::LIGHTNING_BOLT);
    opening.aim(P0, names::WALL_OF_STONE);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell that costs a sacrifice of a creature that dealt damage this turn, which no
/// starting position holds: player 0 deals 1 damage to player 1 with Prodigal Pyromancer, then
/// casts this spell, sacrificing the Pyromancer.
fn damage_dealer_sacrificed(def: &'static CardDef) -> Option<Opening> {
    let mut wanted = false;
    for part in def.front().additional_cost {
        if let CostPart::Chosen(CostAction::Sacrifice, chosen) = part {
            chosen.filter.walk(&mut |node| {
                wanted |= matches!(node, Node::Filter(Filter::DealtDamageAsSourceThisTurn));
            });
        }
    }
    if !wanted {
        return None;
    }
    let pinger = names::PRODIGAL_PYROMANCER;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast sacrificing a creature that dealt damage",
    );
    opening.permanent(P0, pinger);
    opening.admit(def, pinger);
    opening.stimuli.extend([
        Stimulus::Try(Action::activate(P0, pinger, 0)),
        Stimulus::Aim(Action::answer(
            P0,
            DecisionKind::Target,
            Pick::Player { player: P1 },
        )),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// For a spell that targets a creature that dealt damage this turn, which no starting position
/// holds: player 0 deals 1 damage to player 1 with Prodigal Pyromancer, then casts this spell at
/// the Pyromancer.
fn damage_dealer_targeted(def: &'static CardDef) -> Option<Opening> {
    let wanted = (def.front().abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| {
            let mut dealer = false;
            spec.filter.walk(&mut |node| {
                dealer |= matches!(node, Node::Filter(Filter::DealtDamageAsSourceThisTurn));
            });
            spec.kind == TargetKind::Permanent && dealer
        });
    if !wanted {
        return None;
    }
    let pinger = names::PRODIGAL_PYROMANCER;
    let mut opening = Opening::new(def, Place::Hand, "cast at a creature that dealt damage");
    opening.permanent(P0, pinger);
    opening.admit(def, pinger);
    opening.stimuli.extend([
        Stimulus::Try(Action::activate(P0, pinger, 0)),
        Stimulus::Aim(Action::answer(
            P0,
            DecisionKind::Target,
            Pick::Player { player: P1 },
        )),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// For a spell that targets a creature whose power is at least your life total, which a starting
/// life total of 20 rarely admits: player 0 starts at 1 life and player 1 controls a creature.
fn power_at_least_life_target(def: &'static CardDef) -> Option<Opening> {
    let wanted = (def.front().abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| {
            let mut compared = false;
            spec.filter.walk(&mut |node| {
                if let Node::Filter(Filter::Stat {
                    stat: Stat::Power,
                    cmp: Comparison::AtLeast | Comparison::MoreThan,
                    value: StatValue::Amount(Amount::Life(Players::You)),
                }) = node
                {
                    compared = true;
                }
            });
            spec.kind == TargetKind::Permanent && compared
        });
    if !wanted {
        return None;
    }
    let creature = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast at a creature with power at least your life total",
    );
    opening.start.setup.players[P0.index()].life = 1;
    opening.permanent(P1, creature);
    opening.admit(def, creature);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell that targets a blue instant spell, which the other openings' leads are not:
/// player 1 casts Opt, and player 0 casts this spell at it.
fn blue_instant_to_answer(def: &'static CardDef) -> Option<Opening> {
    let lead = names::OPT;
    let instant = CARDS.get(lead)?;
    let wanted = (def.front().spell_ability().into_iter())
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| {
            spec.kind == TargetKind::Spell && matches(spec.filter, instant, P1, Zone::Stack)
        });
    if !wanted {
        return None;
    }
    let mut opening = stack::opponent_lead(def, "respond to a blue instant", lead);
    opening.permanent(P1, names::ISLAND);
    opening.admit(def, lead);
    opening
        .stimuli
        .push(Stimulus::TryRespond(P0, Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell that targets a spell cast from a graveyard, which the other openings' leads are
/// not: player 1 casts Think Twice with flashback, and player 0 casts this spell at it.
fn flashback_spell_to_answer(def: &'static CardDef) -> Option<Opening> {
    let mut wanted = false;
    for spec in (def.front().spell_ability().into_iter())
        .flat_map(vellum_card::Ability::targets)
        .filter(|spec| spec.kind == TargetKind::Spell)
    {
        spec.filter.walk(&mut |node| {
            wanted |= matches!(node, Node::Filter(Filter::CastFrom(Zone::Graveyard)));
        });
    }
    if !wanted {
        return None;
    }
    let lead = names::THINK_TWICE;
    let mut opening = stack::opponent_lead(def, "respond to a spell cast from a graveyard", lead);
    opening.stimuli.clear();
    opening.admit(def, lead);
    for _ in 0..3 {
        opening.permanent(P1, names::ISLAND);
    }
    let setup = &mut opening.start.setup.players[P1.index()];
    setup.graveyard = Vec::leak(vec![lead]);
    setup.hand = Vec::leak(setup.hand.iter().copied().filter(|&c| c != lead).collect());
    opening.stimuli.extend([
        Stimulus::CastFrom(P1, lead, Zone::Graveyard),
        Stimulus::TryRespond(P0, Action::cast(P0, def.name)),
    ]);
    Some(opening)
}

/// For a spell that targets the nth spell cast this turn ([`Filter::SpellCastOrdinalThisTurn`]),
/// which a lone spell is only when n is one: player 1 casts and resolves the spells before it,
/// then casts Opt, and player 0 casts this spell at it. One player casts them all, so the number
/// is the same whether it counts every player's spells or only the caster's.
fn numbered_spell_to_answer(def: &'static CardDef) -> Option<Opening> {
    let mut wanted = None;
    for spec in (def.front().spell_ability().into_iter())
        .flat_map(vellum_card::Ability::targets)
        .filter(|spec| spec.kind == TargetKind::Spell)
    {
        spec.filter.walk(&mut |node| {
            if let Node::Filter(Filter::SpellCastOrdinalThisTurn(number)) = node {
                wanted = Some(number.number());
            }
        });
    }
    let earlier = wanted?.checked_sub(1).filter(|&n| n > 0)?;
    let (before, answered) = (names::REACH_THROUGH_MISTS, names::OPT);
    let mut opening = stack::opponent_lead(def, "respond to a later spell of the turn", before);
    opening.stimuli.clear();
    opening.admit(def, before);
    for _ in 0..earlier {
        opening.permanent(P1, names::ISLAND);
        opening
            .stimuli
            .extend([Stimulus::Act(Action::cast(P1, before)), Stimulus::Resolve]);
    }
    // The lead put one of the earlier spells in the hand, and `hand` never adds a second copy.
    let setup = &mut opening.start.setup.players[P1.index()];
    let copies = vec![before; usize::from(earlier) - 1];
    setup.hand = Vec::leak([setup.hand, &copies].concat());
    opening.permanent(P1, names::ISLAND);
    opening.cast(def, P1, answered);
    opening
        .stimuli
        .push(Stimulus::TryRespond(P0, Action::cast(P0, def.name)));
    Some(opening)
}

/// For a spell that targets a card in exile, as Runic Repetition does: a card with flashback
/// starts there, owned by its caster.
fn exiled_card_target(def: &'static CardDef) -> Option<Opening> {
    (def.front().spell_ability().into_iter())
        .flat_map(vellum_card::Ability::targets)
        .any(|spec| spec.kind == TargetKind::ExiledCard)
        .then(|| {
            let mut opening = Opening::new(def, Place::Hand, "cast at a card in exile");
            opening.start.setup.players[P0.index()].exile = &[names::THINK_TWICE];
            opening.admit(def, names::THINK_TWICE);
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(P0, def.name)));
            opening
        })
}

/// For a spell whose additional cost reveals a card that no card in the usual hand is, as the
/// colorless creature card of Titan's Presence, or beholds and exiles one: the simplest such card
/// joins the hand.
fn card_to_reveal(def: &'static CardDef) -> Option<Opening> {
    let filter = def.front().additional_cost.iter().find_map(|part| {
        if let CostPart::Chosen(CostAction::Reveal, chosen) = part {
            Some(chosen.filter)
        } else if let CostPart::BeholdAndExile(quality) = part {
            Some(**quality)
        } else {
            None
        }
    })?;
    let mut opening = Opening::new(def, Place::Hand, "cast with a card to reveal");
    let held = |name: &str| opening.start.setup.players[P0.index()].hand.contains(&name);
    let (_, revealed) = partners::candidate(def, filter, &held)?;
    opening.hand(P0, revealed.card);
    opening.admit(def, revealed.card);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    Some(opening)
}
