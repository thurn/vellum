//! Openings for what a temporary change gives: a color or a creature type that replaces the ones
//! an object already had, a bonus that counts attackers, and a change to a group that has no
//! member on the ordinary boards.
//!
//! An animated land is colorless and has no creature type, so "becomes a blue Bird" and "becomes
//! blue and a Bird in addition to its other colors and types" end the same way. These openings
//! give the object another color or type first.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Colors, Condition, CostAction, CostPart, CounterKind,
    Duration, Effect, FaceIx, Filter, Keywords, Measure, Modification, Node, Objects, Protection,
    Seat, Subject, TriggerEvent, TurnStep, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use super::apart::{IN_PLAY, bare, place_of, play};
use super::has_effect;
use super::sequences::{add_mana_lands, find_safe_among, safe_permanents};
use super::sequences_board::ensure_tapped;
use crate::derive::candidates::Reading;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners};
use crate::derive::recipe::{Opening, cast_partner, matches, players};
use crate::derive::witness::damage::add_permanent;
use crate::derive::witness::expiry;
use crate::derive::witness::modification::PROTECTION_CASES;
use crate::{CARDS, names, props};

/// The openings of this module and of [`super::acted_on`], played after every other opening of
/// `def` so that no earlier scenario's number changes.
pub(in crate::derive) fn temporary_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        recolored(def, i, ability, &mut out);
        retyped(def, i, ability, &mut out);
        another_card_type(def, i, ability, &mut out);
        out.extend(attack_past_a_protected_color(def, i, ability));
        attack_with_a_counted_partner(def, ability, &mut out);
        group_without_members(def, i, ability, &mut out);
        out.extend(change_a_blocker(def, i, ability));
    }
    super::acted_on::openings(def, &mut out);
    out.extend(expiry::typed_token_sacrificed_for_mana(def));
    out
}

/// Add what pays the chosen parts of an activated ability's cost: a permanent to sacrifice or
/// tap, or a card in the graveyard to exile. False when nothing in the pool pays one.
pub(super) fn supply_costs(def: &CardDef, ability: &Ability, opening: &mut Opening) -> bool {
    for part in ability.cost().parts() {
        let CostPart::Chosen(action, chosen) = part else {
            continue;
        };
        match (chosen.zone, chosen.measure) {
            (Zone::Battlefield, Measure::Count(n)) if !matches!(action, CostAction::Untap) => {
                let yours = |filter| {
                    partners::candidate(def, filter, &|_| false).filter(|&(seat, _)| seat == P0)
                };
                let both = Filter::All(Vec::leak(vec![
                    chosen.filter,
                    Filter::Whose(&vellum_card::Players::You),
                ]));
                let Some((_, fodder)) = yours(both) else {
                    return false;
                };
                for _ in 0..n {
                    add_permanent(opening, def, P0, fodder);
                }
            }
            (Zone::Graveyard, Measure::Count(n)) => {
                let pool = [
                    props::GREEN_CREATURE.card,
                    names::FOREST,
                    props::ARTIFACT.card,
                    props::SORCERY.card,
                ];
                let Some(card) = pool.into_iter().find(|&name| {
                    name != def.name
                        && CARDS
                            .get(name)
                            .is_some_and(|c| matches(chosen.filter, c, P0, Zone::Graveyard))
                }) else {
                    return false;
                };
                let setup = &mut opening.start.setup.players[P0.index()];
                let mut cards = setup.graveyard.to_vec();
                cards.extend(std::iter::repeat_n(card, usize::from(n)));
                setup.graveyard = Vec::leak(cards);
            }
            _ => {}
        }
    }
    true
}

/// Play ability `i`, paying its costs. A trigger on casting a spell, or on another permanent
/// entering, gets one more copy of a card that causes it each time.
fn resolve(def: &'static CardDef, i: usize, ability: &Ability, opening: &mut Opening) -> bool {
    if let Some(trigger) = ability.trigger()
        && let (event @ (TriggerEvent::Casts | TriggerEvent::Enters), filter) = (
            trigger.event,
            match trigger.subject {
                Subject::A(filter) | Subject::Another(filter) => filter,
                _ => return supply_costs(def, ability, opening) && play(def, i, ability, opening),
            },
        )
    {
        let zone = if event == TriggerEvent::Casts {
            Zone::Stack
        } else {
            Zone::Battlefield
        };
        if trigger.delayed || !players(trigger.whose).contains(&P0) {
            return false;
        }
        let Some(spell) = cast_partner(def, P0, filter, zone) else {
            return false;
        };
        let Some(card) = CARDS.get(spell) else {
            return false;
        };
        add_mana_lands(opening, P0, card.front().cost);
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.hand = Vec::leak([setup.hand, &[spell]].concat());
        opening.admit(def, spell);
        opening.stimuli.push(Stimulus::Try(Action::cast(P0, spell)));
        return true;
    }
    supply_costs(def, ability, opening) && play(def, i, ability, opening)
}

/// Whether an instruction of `ability`, in one of its modes or outside them, satisfies `pred`.
fn in_any_mode(ability: &Ability, pred: &impl Fn(&Effect) -> bool) -> bool {
    ability.data_effects().any(|effect| effect.any(pred))
}

/// Keep `opening`, and where `ability` changes something until end of turn, keep a copy of it
/// that plays on past the cleanup step.
pub(super) fn keep(ability: &Ability, mut opening: Opening, out: &mut Vec<Opening>) {
    opening.stimuli.push(Stimulus::Keep);
    let temporary = in_any_mode(ability, &|e| {
        matches!(
            e,
            Effect::Modify {
                duration: Duration::EndOfTurn,
                ..
            }
        )
    });
    if temporary {
        let mut stimuli = opening.stimuli.clone();
        stimuli.push(Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep));
        let later = Opening {
            label: format!("{} and on to the next upkeep", opening.label),
            stimuli,
            ..opening
        };
        out.push(opening);
        out.push(later);
    } else {
        out.push(opening);
    }
}

/// What `ability` temporarily does to its own source.
fn own_changes(ability: &Ability) -> Vec<Modification> {
    let found = std::cell::RefCell::new(Vec::new());
    has_effect(ability, &|e| {
        if let Effect::Modify {
            objects: Objects::This,
            modifications,
            ..
        } = *e
        {
            found.borrow_mut().extend_from_slice(modifications);
        }
        false
    });
    found.into_inner()
}

/// Under Painter's Servant every object is the chosen color as well as its own. "Becomes white"
/// takes that color away ([CR 105.3]), and "is white in addition to its other colors" does not.
///
/// [CR 105.3]: https://yawgatog.com/resources/magic-rules/#R1053
fn recolored(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    let Some(set) = own_changes(ability).into_iter().find_map(|m| match m {
        Modification::SetColorWords(words) => Some(words.read(&Words::NONE)),
        _ => None,
    }) else {
        return;
    };
    let Some(other) = Colors::EACH.into_iter().find(|&c| !set.contains(c)) else {
        return;
    };
    if place_of(ability) == Place::Hand || def.name == names::PAINTERS_SERVANT {
        return;
    }
    let mut opening = bare(def, IN_PLAY, "become a color after having another");
    opening.permanent(P0, names::ISLAND);
    opening.permanent(P0, names::ISLAND);
    opening.cast(def, P0, names::PAINTERS_SERVANT);
    opening.stimuli.push(Stimulus::Aim(ME.chooses_color(other)));
    if resolve(def, i, ability, &mut opening) {
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Animate the source, make it a Coward with Boldwyr Intimidator, and animate it again.
/// "Becomes a Golem artifact creature" takes the other creature type away ([CR 205.1a]), and "becomes
/// an Elemental creature. It's still a land" does not ([CR 205.1b]).
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
/// [CR 205.1b]: https://yawgatog.com/resources/magic-rules/#R2051b
fn retyped(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    if !own_changes(ability).iter().any(|m| {
        matches!(
            m,
            Modification::SetSubtypeWord(_) | Modification::AddSubtypeWord(_)
        )
    }) || place_of(ability) == Place::Hand
        || def.name == names::BOLDWYR_INTIMIDATOR
    {
        return;
    }
    let mut opening = bare(def, IN_PLAY, "become a creature type after having another");
    if !resolve(def, i, ability, &mut opening) {
        return;
    }
    opening.permanent(P0, names::MOUNTAIN);
    opening.permanent(P0, names::BOLDWYR_INTIMIDATOR);
    opening.admit(def, names::BOLDWYR_INTIMIDATOR);
    opening.stimuli.push(Stimulus::Try(Action::activate(
        P0,
        names::BOLDWYR_INTIMIDATOR,
        1,
    )));
    opening.aim(P0, def.name);
    if resolve(def, i, ability, &mut opening) {
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Under Enchanted Evening every permanent is an enchantment as well, so "becomes an artifact
/// creature in addition to its other types" keeps that type and "becomes an artifact creature"
/// does not. The witness with Enchanted Evening covers an ability that needs nothing but mana.
/// These need an event, a target or something to sacrifice.
fn another_card_type(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    let adds = has_effect(ability, &|e| {
        matches!(e, Effect::Modify { modifications, .. }
            if modifications.iter().any(|m| matches!(m, Modification::AddTypes(_))))
    });
    let sacrifices = ability
        .cost()
        .parts()
        .iter()
        .any(|p| matches!(p, CostPart::Chosen(CostAction::Sacrifice, _)));
    if !adds || (ability.trigger().is_none() && !sacrifices) {
        return;
    }
    let target = match ability.targets() {
        [] => None,
        [spec] => match partners::candidate(def, spec.filter, &|_| false) {
            Some(found) => Some(found),
            None => return,
        },
        _ => return,
    };
    let place = place_of(ability);
    let ends_with_the_source = place == Place::Hand
        && target.is_some()
        && has_effect(ability, &|e| {
            matches!(
                e,
                Effect::Modify {
                    duration: Duration::WhileSource(_),
                    ..
                }
            )
        });
    for (label, evening) in [
        ("change types with every permanent an enchantment", true),
        ("change types and lose the source", false),
    ] {
        if !evening && !ends_with_the_source {
            continue;
        }
        let mut opening = bare(def, place, label);
        if evening {
            opening.permanent(P0, names::ENCHANTED_EVENING);
            opening.admit(def, names::ENCHANTED_EVENING);
        }
        if let Some((seat, permanent)) = target {
            add_permanent(&mut opening, def, seat, permanent);
        }
        if !resolve(def, i, ability, &mut opening) {
            continue;
        }
        if let Some((_, permanent)) = target {
            opening.aim(P0, permanent.card);
        }
        if !evening {
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, names::ISLAND);
            opening.cast(def, P0, names::BOOMERANG);
            opening.aim(P0, def.name);
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Give the source protection from a color and attack past a creature of that color, which
/// can't block it ([CR 702.16f]). Without the protection the opponent is asked for a block.
///
/// [CR 702.16f]: https://yawgatog.com/resources/magic-rules/#R70216f
fn attack_past_a_protected_color(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
) -> Option<Opening> {
    if ability.kind() != AbilityKind::Activated
        || !def.front().types.contains(Types::CREATURE)
        || !ability.targets().is_empty()
    {
        return None;
    }
    let color = own_changes(ability).into_iter().find_map(|m| match m {
        Modification::AddProtection(Protection::ColorWords(words)) => {
            Some(words.read(&Words::NONE))
        }
        _ => None,
    })?;
    let &(_, _, blocker, ..) = PROTECTION_CASES
        .iter()
        .find(|&&(case, _, blocker, ..)| color.contains(case) && blocker != def.name)?;
    let mut opening = bare(
        def,
        IN_PLAY,
        "attack past a creature of the protected color",
    );
    opening.permanent(P1, blocker);
    opening.admit(def, blocker);
    if !resolve(def, i, ability, &mut opening) {
        return None;
    }
    opening
        .stimuli
        .extend([Stimulus::AttackThrough(TURN), Stimulus::Keep]);
    Some(opening)
}

/// A permanent that `filter` accepts, once it attacks or blocks if it must, with one of
/// `keywords` unless there are none.
fn combatant(
    def: &CardDef,
    filter: Filter,
    keywords: Keywords,
    seat: Seat,
) -> Option<&'static str> {
    let fits = |card: &CardDef| {
        let permanent = Permanent::new(card.name);
        (keywords == Keywords::NONE || card.front().keywords.intersects(keywords))
            && partners::matches(filter, seat, &|part| match part {
                Filter::Attacking | Filter::Blocking => Some(true),
                part => partners::printed(part, permanent, card.front(), Zone::Battlefield),
            }) == Some(true)
    };
    // Abilities of its own could change the combat on the way to the next turn, above all a rule
    // such as "attacks each combat if able".
    let plain = |card: &CardDef| card.front().abilities.is_empty();
    let unruled = |card: &CardDef| card.front().abilities.iter().all(|a| a.rule().is_none());
    let cards = safe_permanents();
    let accepted = || {
        let alike = |part| match part {
            Filter::Attacking | Filter::Blocking => Some(Some(true)),
            Filter::Whose(_) | Filter::Owned(_) => Some(partners::matches(part, seat, &|_| None)),
            _ => None,
        };
        let reading = Reading {
            zone: Zone::Battlefield,
            tapped: false,
            alike: &alike,
            unknown_is_no: false,
        };
        cards.accepted(cards.ask(filter, reading))
    };
    find_safe_among(def, accepted(), |card| plain(card) && fits(card))
        .or_else(|| find_safe_among(def, accepted(), |card| unruled(card) && fits(card)))
        .or_else(|| find_safe_among(def, accepted(), fits))
}

fn mentions(filter: Filter, wanted: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| found |= matches!(node, Node::Filter(f) if *f == wanted));
    found
}

/// Attack beside a creature that the source's bonus counts ("for each other attacking Ally"),
/// and beside one with another power where the bonus is the source's own power.
fn attack_with_a_counted_partner(def: &'static CardDef, ability: &Ability, out: &mut Vec<Opening>) {
    let attacks = ability.trigger().is_some_and(|t| {
        t.event == TriggerEvent::Attacks && matches!(t.subject, Subject::This) && !t.delayed
    });
    if !attacks {
        return;
    }
    let amount = std::cell::Cell::new(None);
    has_effect(ability, &|e| {
        if let Effect::Modify { modifications, .. } = e {
            for m in *modifications {
                if let Modification::ModifyPtBy { power, .. } = m {
                    amount.set(Some(**power));
                }
            }
        }
        false
    });
    let partner = match amount.get() {
        Some(Amount::Count(
            Objects::Other(Objects::All {
                zone: Zone::Battlefield,
                filter,
            })
            | Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        )) if mentions(*filter, Filter::Attacking) => {
            combatant(def, *filter, Keywords::NONE, P0).map(Permanent::new)
        }
        Some(Amount::Power(Objects::This)) if !ability.targets().is_empty() => {
            Some(Permanent::new(props::GREEN_CREATURE.card).counters(CounterKind::PlusOne, 3))
        }
        _ => None,
    };
    let Some(partner) = partner else {
        return;
    };
    let mut opening = bare(
        def,
        IN_PLAY,
        "attack beside a creature the bonus depends on",
    );
    add_permanent(&mut opening, def, P0, partner);
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers));
    keep(ability, opening, out);
}

/// The first group on the battlefield that an instruction of `ability` acts on, and whether the
/// instruction untaps it, shrinks it (by how much) or takes keywords from it.
struct Group {
    filter: Filter,
    untaps: bool,
    lowered: u8,
    loses: Keywords,
}

fn groups(ability: &Ability) -> Vec<Group> {
    let found = std::cell::RefCell::new(Vec::new());
    in_any_mode(ability, &|e| {
        let (objects, untaps, modifications) = match *e {
            Effect::Untap(objects) => (objects, true, &[][..]),
            Effect::Modify {
                objects,
                modifications,
                ..
            } => (objects, false, modifications),
            Effect::AddCounters { objects, .. } => (objects, false, &[][..]),
            _ => return false,
        };
        let (Objects::All {
            zone: Zone::Battlefield,
            filter,
        }
        | Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) = objects
        else {
            return false;
        };
        let mut group = Group {
            filter,
            untaps,
            lowered: 0,
            loses: Keywords::NONE,
        };
        for m in modifications {
            match *m {
                Modification::ModifyPt(_, t) if t < 0 => group.lowered = t.unsigned_abs(),
                Modification::LoseKeywords(keywords) => {
                    group.loses = group.loses.union(keywords);
                }
                _ => {}
            }
        }
        found.borrow_mut().push(group);
        false
    });
    found.into_inner()
}

/// Whether the ordinary board already has a permanent in `filter`.
fn has_member(def: &'static CardDef, place: Place, filter: Filter) -> bool {
    let start = Opening::new(def, place, "").start;
    [P0, P1].into_iter().any(|seat| {
        (start.setup.players[seat.index()].permanents.iter()).any(|p| {
            p.card != def.name
                && CARDS
                    .get(p.card)
                    .is_some_and(|c| matches(filter, c, seat, Zone::Battlefield))
        })
    })
}

/// Use an ability on a group ("creatures you control", "attacking creatures with flying") that
/// no permanent of the ordinary board belongs to, beside one that does. A creature that would
/// shrink has the counters to survive, one that would untap starts tapped, and one that would
/// lose a keyword has it.
fn group_without_members(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    out: &mut Vec<Opening>,
) {
    let when_attacked = def.front().cast_condition.is_some_and(|condition| {
        condition.any(&|c| matches!(c, Condition::BeenAttackedThisStep(_)))
    });
    let turned_up = ability.trigger().is_some_and(|t| {
        t.event == TriggerEvent::TurnedFaceUp && matches!(t.subject, Subject::This)
    });
    for group in groups(ability) {
        // Other openings put an ordinary creature beside a card that helps "creatures you control".
        let ordinary = CARDS
            .get(props::GREEN_CREATURE.card)
            .is_some_and(|c| matches(group.filter, c, P0, Zone::Battlefield))
            && !(group.untaps || when_attacked || turned_up);
        if group.loses == Keywords::NONE
            && (ordinary || has_member(def, place_of(ability), group.filter))
        {
            continue;
        }
        if mentions(group.filter, Filter::Token) {
            act_on_tokens(def, i, ability, &group, out);
            continue;
        }
        let attacking = mentions(group.filter, Filter::Attacking);
        let Some((seat, card)) = [P1, P0].into_iter().find_map(|seat| {
            if (attacking || when_attacked) && seat == P1 {
                return None;
            }
            combatant(def, group.filter, group.loses, seat).map(|card| (seat, card))
        }) else {
            continue;
        };
        let mut member = Permanent::new(card);
        if group.lowered > 0 {
            member = member.counters(CounterKind::PlusOne, group.lowered + 2);
        }
        let place = if turned_up {
            Place::Hand
        } else {
            place_of(ability)
        };
        let mut opening = bare(def, place, "act on a group with one member");
        add_permanent(&mut opening, def, seat, member);
        if group.untaps {
            ensure_tapped(&mut opening, seat, card);
        }
        if when_attacked {
            cast_when_attacked(def, ability, opening, out);
            continue;
        }
        if turned_up {
            for land in [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ] {
                for _ in 0..3 {
                    opening.permanent(P0, land);
                }
            }
            // Neither oracle can start with a permanent face down, so it is cast that way.
            let ward =
                def.front().casting.iter().any(|option| {
                    matches!(option.option_kind(), vellum_card::OptionKind::Disguise)
                });
            let down = if ward {
                FaceIx::DOWN_WARD
            } else {
                FaceIx::DOWN
            };
            opening.stimuli.extend([
                Stimulus::Try(ME.casts_face(def.name, down)),
                Stimulus::Try(Action::TurnFaceUp {
                    player: P0,
                    card: def.name,
                }),
            ]);
        } else if attacking {
            if ability.kind() == AbilityKind::Triggered {
                if attack_with_the_source(def, ability, &mut opening) {
                    keep(ability, opening, out);
                }
                continue;
            }
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers));
            opening.stimuli.push(Stimulus::PassPriorityTo(P0));
            if !resolve(def, i, ability, &mut opening) {
                continue;
            }
        } else if !resolve(def, i, ability, &mut opening) {
            continue;
        }
        keep(ability, opening, out);
    }
}

/// Attack with a source whose attack trigger changes a group of attackers. A Vehicle is crewed
/// first, by a creature that stays behind.
fn attack_with_the_source(def: &'static CardDef, ability: &Ability, opening: &mut Opening) -> bool {
    if !ability.trigger().is_some_and(|t| {
        t.event == TriggerEvent::Attacks && matches!(t.subject, Subject::This) && !t.delayed
    }) {
        return false;
    }
    if !def.front().types.contains(Types::CREATURE) {
        let Some(crew) = def.front().abilities.iter().position(|a| {
            a.cost().parts().iter().any(|part| {
                matches!(part, CostPart::Chosen(CostAction::Tap, chosen)
                    if matches!(chosen.measure, Measure::TotalPower(..=2)))
            })
        }) else {
            return false;
        };
        let Ok(crew) = u8::try_from(crew) else {
            return false;
        };
        opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, crew)));
    }
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers));
    true
}

/// Act on a group of tokens. Neither oracle can start with a token on the battlefield, so a
/// spell creates two, under enough copies of Glorious Anthem that they survive.
fn act_on_tokens(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    group: &Group,
    out: &mut Vec<Opening>,
) {
    let Some(alarm) = CARDS.get(names::RAISE_THE_ALARM) else {
        return;
    };
    let soldier = alarm.tokens[0];
    let token = Permanent::token(soldier.name);
    let fits = partners::matches(group.filter, P0, &|part| {
        partners::printed(part, token, soldier.front(), Zone::Battlefield)
    }) == Some(true);
    if !fits || def.name == names::RAISE_THE_ALARM || def.name == names::GLORIOUS_ANTHEM {
        return;
    }
    let mut opening = bare(def, place_of(ability), "act on a group of tokens");
    if group.lowered > 0 {
        for _ in 0..=group.lowered {
            opening.permanent(P0, names::GLORIOUS_ANTHEM);
        }
        opening.admit(def, names::GLORIOUS_ANTHEM);
    }
    opening.cast(def, P0, names::RAISE_THE_ALARM);
    if resolve(def, i, ability, &mut opening) {
        keep(ability, opening, out);
    }
}

/// Cast a spell that needs an attack against its caster on the opponent's turn. The opponent
/// takes an extra turn where the change lasts until end of turn, since "until your next turn"
/// would otherwise end at the same moment.
fn cast_when_attacked(
    def: &'static CardDef,
    ability: &Ability,
    mut opening: Opening,
    out: &mut Vec<Opening>,
) {
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    opening.permanent(P1, names::AEGIS_AUTOMATON);
    opening.admit(def, names::AEGIS_AUTOMATON);
    let attacked = [
        Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareAttackers),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
        Stimulus::Keep,
    ];
    let mut stimuli = opening.stimuli.clone();
    stimuli.extend(attacked);
    out.push(Opening {
        label: format!("{} when attacked", opening.label),
        stimuli,
        ..opening
    });
    if has_effect(ability, &|e| {
        matches!(
            e,
            Effect::Modify {
                duration: Duration::EndOfTurn,
                ..
            }
        )
    }) {
        for _ in 0..5 {
            opening.permanent(P1, names::ISLAND);
        }
        opening.hand(P1, names::TIME_WARP);
        opening.admit(def, names::TIME_WARP);
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P1, names::TIME_WARP)),
            Stimulus::Aim(THEM.targets_player(THEM)),
        ]);
        opening.stimuli.extend(attacked);
        opening
            .stimuli
            .push(Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep));
        opening.label = format!("{} when attacked and into an extra turn", opening.label);
        out.push(opening);
    }
}

/// Change the power and toughness of a blocking creature that survives, and stop before damage.
/// The openings that go on to the next turn end after the change does.
fn change_a_blocker(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let [target] = ability.targets() else {
        return None;
    };
    let ancients = names::INDOMITABLE_ANCIENTS;
    if ability.trigger().is_some()
        || !mentions(target.filter, Filter::Blocking)
        || def.name == ancients
        || !has_effect(ability, &|e| {
            matches!(e, Effect::Modify { objects: Objects::Target(_), modifications, .. }
                if modifications.iter().any(|m| matches!(m, Modification::ModifyPt(..))))
        })
    {
        return None;
    }
    let mut opening = bare(def, place_of(ability), "change a creature as it blocks");
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    opening.permanent(P1, names::AEGIS_AUTOMATON);
    opening.admit(def, names::AEGIS_AUTOMATON);
    opening.permanent(P0, ancients);
    opening.admit(def, ancients);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
        Stimulus::PassPriorityTo(P0),
    ]);
    if !resolve(def, i, ability, &mut opening) {
        return None;
    }
    opening.aim(P0, ancients);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
