//! Gated openings that exercise effect amounts, placed counters, conditional costs,
//! sequences and searches whose results are otherwise hidden or saturated.

use crate::derive::witness::damage::dealt_by_this;
use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Condition, CostPart, CounterKind, Duration,
    Effect, Face, Filter, KeywordEffect, Keywords, Node, Objects, Players, Replaced, Span, Subject,
    Subtype, Tally, TargetKind, TriggerEvent, TurnStep, Types,
};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Permanent};

use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{Opening, players, source_name};
use crate::{names, props};

mod acted_on;
mod another_target;
mod apart;
mod choices;
mod copies;
mod counted;
mod dealt;
mod modes;
mod reach;
mod recipients;
mod refused;
mod searched;
mod sequences;
mod sequences_board;
mod shielded;
mod temporary;
mod told_apart;

pub(in crate::derive) use apart::apart_openings;
pub(in crate::derive) use copies::copy_openings;
pub(in crate::derive) use recipients::{recipient_openings, sequence_openings};
pub(in crate::derive) use temporary::temporary_openings;
pub(in crate::derive) use told_apart::{told_apart_openings, told_apart_unavailable};

/// Gated openings appended after the standard openings so existing scenario numbers stay put.
pub(in crate::derive) fn effect_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    clash_openings(def, &mut out);
    phase_out_openings(def, &mut out);
    activated_permit_from_exile_openings(def, &mut out);
    large_combat_target_openings(def, &mut out);
    cycling_trigger_openings(def, &mut out);
    sacrifice_trigger_openings(def, &mut out);
    dies_targeting_own_creature_openings(def, &mut out);
    equipment_other_dies_openings(def, &mut out);
    tally_activated_openings(def, &mut out);
    subtype_search_openings(def, &mut out);
    modes::openings(def, &mut out);
    super::modification::modification_openings(def, &mut out);
    choices::openings(def, &mut out);
    super::keywords::keyword_openings(def, &mut out);
    super::own::static_layer_openings(def, &mut out);
    out.extend(crate::derive::recipe::exiled_instead_openings(def));
    super::damage::damage_openings(def, &mut out);
    super::library::library_openings(def, &mut out);
    super::regeneration::dies_destroy_shield_openings(def, &mut out);
    super::blocks::openings(def, &mut out);
    out
}

pub(super) fn has_effect(ability: &Ability, pred: &impl Fn(&Effect) -> bool) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(pred))
}

fn without(cards: &[&'static str], card: &str) -> &'static [&'static str] {
    Vec::leak(cards.iter().copied().filter(|&c| c != card).collect())
}

/// Put a high-mana-value card on top of player 0's library so player 0 wins a clash against
/// the opponent's top Island (mana value 0).
fn clash_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let has_clash = |a: &Ability| {
        has_effect(a, &|e| {
            matches!(e, Effect::Keyword(KeywordEffect::Clash { .. }))
        })
    };
    if def
        .front()
        .abilities
        .iter()
        .any(|a| matches!(a.kind(), AbilityKind::Spell | AbilityKind::Triggered) && has_clash(a))
        && def.name != names::GRIZZLED_OUTRIDER
    {
        let mut opening = Opening::new(def, Place::Hand, "win a clash");
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.library = Vec::leak([&[names::GRIZZLED_OUTRIDER], setup.library].concat());
        opening.admit(def, names::GRIZZLED_OUTRIDER);
        opening
            .stimuli
            .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
        out.push(opening);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !has_clash(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(def, place, "activate and win a clash");
            let setup = &mut opening.start.setup.players[P0.index()];
            setup.library = Vec::leak([&[names::GRIZZLED_OUTRIDER], setup.library].concat());
            opening.admit(def, names::GRIZZLED_OUTRIDER);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Advance past the opponent's next untap step after phasing a creature out so any earlier
/// step in the sequence (such as placing a counter before phasing out) is visible again.
fn phase_out_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let phases_out = |e: &Effect| {
        matches!(
            e,
            Effect::PhaseOut(_) | Effect::PhaseOutUntilThisLeaves { .. }
        )
    };
    let has_phase = |a: &Ability| has_effect(a, &phases_out);
    if def
        .front()
        .abilities
        .iter()
        .any(|a| matches!(a.kind(), AbilityKind::Spell | AbilityKind::Triggered) && has_phase(a))
    {
        let mut opening = Opening::new(def, Place::Hand, "phase out and wait to phase back in");
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, props::FLIER.card);
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !has_phase(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening =
                Opening::new(def, place, "activate phase out and wait to phase back in");
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            opening.aim(P0, props::FLIER.card);
            opening.stimuli.extend([
                Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Activate an ability that exiles a card and grants a permission to play it, then cast the
/// exiled card so omitting the permission step fails the follow-up cast.
fn activated_permit_from_exile_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let exiles = has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::Exile(_) | Effect::ExileLinked(_) | Effect::ExileUntilThisLeaves(_)
                )
            });
            let permits = has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::PermitCast { .. } | Effect::PermitCastFreeFor { .. }
                )
            });
            if !exiles || !permits {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let next_turn = has_effect(ability, &|e| {
                matches!(
                    e,
                    Effect::PermitCast {
                        duration: Duration::EndOfYourNextTurn,
                        ..
                    } | Effect::PermitCastFreeFor {
                        duration: Duration::EndOfYourNextTurn,
                        ..
                    }
                )
            });
            let spell = props::VANILLA.card;
            let mut opening = Opening::new(
                def,
                place,
                "activate and use a casting permission from exile",
            );
            let setup = &mut opening.start.setup.players[P0.index()];
            setup.library = Vec::leak([&[spell], setup.library].concat());
            setup.hand = without(setup.hand, spell);
            opening.admit(def, spell);
            // Provide permanents to pay an object sacrifice or tap cost if the ability asks for one.
            if ability
                .cost()
                .parts()
                .iter()
                .any(|p| matches!(p, CostPart::Chosen(..)))
            {
                opening.permanent(P0, props::ARTIFACT.card);
                opening.permanent(P0, props::THIEF.card);
            }
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            if next_turn {
                opening
                    .stimuli
                    .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
            }
            opening
                .stimuli
                .extend([Stimulus::CastFrom(P0, spell, Zone::Exile), Stimulus::Keep]);
            out.push(opening);
        }
    }
}

/// Deal damage to an attacking creature large enough to survive neighboring damage amounts.
fn large_combat_target_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let targets_combat = |ability: &Ability| -> Option<bool> {
        let (mut combat, mut flying) = (false, false);
        for target in ability.targets() {
            target.filter.walk(&mut |node| match node {
                Node::Filter(
                    Filter::Attacking
                    | Filter::Blocking
                    | Filter::Blocked
                    | Filter::InCombatWith(..)
                    | Filter::AttackingSameAs(_),
                ) => {
                    combat = true;
                }
                Node::Filter(Filter::Keywords(k)) if k.contains(Keywords::FLYING) => {
                    flying = true;
                }
                _ => {}
            });
        }
        (combat && has_effect(ability, &|e| dealt_by_this(e).next().is_some())).then_some(flying)
    };
    let add_attacker = |opening: &mut Opening, flying: bool| {
        if flying {
            let setup = &mut opening.start.setup.players[P0.index()];
            setup.permanents = Vec::leak(
                [
                    setup.permanents,
                    &[Permanent::new(names::WIND_DRAKE).counters(CounterKind::PlusOne, 8)],
                ]
                .concat(),
            );
            opening.admit(def, names::WIND_DRAKE);
        } else {
            opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
            opening.admit(def, names::INDOMITABLE_ANCIENTS);
        }
    };
    if def.name == names::INDOMITABLE_ANCIENTS || def.name == names::WIND_DRAKE {
        return;
    }
    if let Some(flying) = def
        .front()
        .abilities
        .iter()
        .filter(|a| a.kind() == AbilityKind::Spell)
        .find_map(targets_combat)
    {
        let mut opening = Opening::new(def, Place::Hand, "damage a large attacking creature");
        add_attacker(&mut opening, flying);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(Action::cast(P0, def.name)),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            let Some(flying) = (ability.kind() == AbilityKind::Activated)
                .then(|| targets_combat(ability))
                .flatten()
            else {
                continue;
            };
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening =
                Opening::new(def, place, "activate damage on a large attacking creature");
            add_attacker(&mut opening, flying);
            opening.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Trigger `TriggerEvent::Cycles` with Lonely Sandbar, or cycle it under a replacement that leaves a
/// cycled card alone (`Replaced::PutIntoNotCycled`), including a mana-boundary position when
/// the trigger asks `MayPay` with mana so paying, declining and being unable to pay are all seen.
fn cycling_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::LONELY_SANDBAR {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        let cycle_triggers: Vec<_> = face
            .abilities
            .iter()
            .filter(|a| a.trigger().is_some_and(|t| t.event == TriggerEvent::Cycles))
            .collect();
        let spares_cycled = (face.abilities.iter())
            .filter_map(Ability::replacement)
            .any(|r| matches!(r.replaces, Replaced::PutIntoNotCycled(..)));
        if cycle_triggers.is_empty() && !spares_cycled {
            continue;
        }
        let asks_mana_may_pay = cycle_triggers.iter().any(|a| {
            has_effect(a, &|e| {
                matches!(e, Effect::MayPay { player: Players::You, cost } if cost.mana.mana_value() > 0)
            })
        });
        let p0 = spares_cycled
            || (cycle_triggers.iter())
                .any(|a| a.trigger().is_some_and(|t| players(t.whose).contains(&P0)));
        let p1 = cycle_triggers
            .iter()
            .any(|a| a.trigger().is_some_and(|t| players(t.whose).contains(&P1)));
        if p0 {
            let mut opening = Opening::new(def, place, "cycle a card");
            opening.hand(P0, names::LONELY_SANDBAR);
            opening.admit(def, names::LONELY_SANDBAR);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, names::LONELY_SANDBAR, 2)),
                Stimulus::Keep,
            ]);
            out.push(opening);
            if asks_mana_may_pay {
                let mut boundary = Opening::new(def, place, "cycle a card with no extra mana");
                let setup = &mut boundary.start.setup.players[P0.index()];
                let mut perms: Vec<Permanent> = setup
                    .permanents
                    .iter()
                    .copied()
                    .filter(|p| p.card == def.name)
                    .collect();
                perms.push(Permanent::new(names::ISLAND));
                setup.permanents = Vec::leak(perms);
                boundary.hand(P0, names::LONELY_SANDBAR);
                boundary.admit(def, names::LONELY_SANDBAR);
                boundary.stimuli.extend([
                    Stimulus::Try(Action::activate(P0, names::LONELY_SANDBAR, 2)),
                    Stimulus::Keep,
                ]);
                out.push(boundary);
            }
        }
        if p1 {
            let mut opening = Opening::new(def, place, "opponent cycles a card");
            opening.own_turn(P1);
            opening.hand(P1, names::LONELY_SANDBAR);
            opening.permanent(P1, names::ISLAND);
            opening.admit(def, names::LONELY_SANDBAR);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P1, names::LONELY_SANDBAR, 2)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Trigger `TriggerEvent::Sacrifices` by activating a self-sacrificing creature, artifact or
/// land matching the trigger's subject filter.
fn sacrifice_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let (mut want_creature, mut want_artifact, mut want_land) = (false, false, false);
        for ability in def.face(ix).abilities {
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            if trigger.event != TriggerEvent::Sacrifices || !players(trigger.whose).contains(&P0) {
                continue;
            }
            let (Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)) =
                trigger.subject
            else {
                continue;
            };
            let mut types = Types::NONE;
            filter.walk(&mut |node| {
                if let Node::Filter(Filter::Types(t)) = node {
                    types = types.union(*t);
                }
            });
            if types == Types::NONE {
                want_creature = true;
            } else {
                want_creature |= types.intersects(Types::CREATURE);
                want_artifact |= types.intersects(Types::ARTIFACT);
                want_land |= types.intersects(Types::LAND);
            }
        }
        if want_creature && def.name != names::WHISPERWOOD_ELEMENTAL {
            let mut opening = Opening::new(def, place, "sacrifice another creature");
            opening.permanent(P0, names::WHISPERWOOD_ELEMENTAL);
            opening.admit(def, names::WHISPERWOOD_ELEMENTAL);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, names::WHISPERWOOD_ELEMENTAL, 1)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
        if want_artifact && def.name != names::FLAMECAST_WHEEL {
            let mut opening = Opening::new(def, place, "sacrifice another artifact");
            opening.permanent(P0, names::FLAMECAST_WHEEL);
            opening.admit(def, names::FLAMECAST_WHEEL);
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                names::FLAMECAST_WHEEL,
                0,
            )));
            opening.aim(P0, props::FLIER.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        if want_land && def.name != names::WASTELAND {
            let mut opening = Opening::new(def, place, "sacrifice another land");
            opening.permanent(P0, names::WASTELAND);
            opening.admit(def, names::WASTELAND);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, names::WASTELAND, 1)));
            opening.aim(P0, props::NONBASIC_LAND.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Destroy a permanent with a `Dies`/`Leaves` trigger while player 0 controls another creature
/// so a trigger targeting a creature you control has a legal target.
fn dies_targeting_own_creature_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        let source = source_name(def, place);
        let needs_own = face.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            }) && a.targets().iter().any(|spec| {
                let (mut yours, mut creature) = (false, false);
                spec.filter.walk(&mut |node| match node {
                    Node::Filter(Filter::Whose(
                        Players::You | Players::YouAnd(Players::EachTeammate),
                    )) => yours = true,
                    Node::Filter(Filter::Types(t)) if t.intersects(Types::CREATURE) => {
                        creature = true;
                    }
                    _ => {}
                });
                spec.kind == TargetKind::Permanent && yours && creature
            })
        });
        if !needs_own {
            continue;
        }
        let mut opening = Opening::new(def, place, "die with another creature you control");
        opening.permanent(P0, props::THIEF.card);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, source);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

pub(super) fn equip_ability(face: &Face) -> Option<u8> {
    face.abilities
        .iter()
        .position(|a| {
            a.kind() == AbilityKind::Activated
                && matches!(a.body(), Behavior::Data(Effect::Attach { .. }))
        })
        .and_then(|i| u8::try_from(i).ok())
}

/// Equip one creature and destroy a second creature you control when an Equipment has a
/// non-`AttachedTo` dies/leaves trigger whose effect acts on `Objects::AttachedTo`.
fn equipment_other_dies_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face
            .subtypes
            .read(&Words::NONE)
            .contains(Subtype::Equipment)
        {
            continue;
        }
        let Some(equip_ix) = equip_ability(face) else {
            continue;
        };
        let needs_pair = face.abilities.iter().any(|a| {
            let other_dies = a.trigger().is_some_and(|t| {
                !t.delayed
                    && !matches!(t.subject, Subject::AttachedTo | Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            });
            if !other_dies {
                return false;
            }
            let mut uses_attached = false;
            a.walk(&mut |node| {
                if matches!(node, Node::Objects(Objects::AttachedTo)) {
                    uses_attached = true;
                }
            });
            uses_attached
        });
        if !needs_pair {
            continue;
        }
        let source = source_name(def, place);
        let mut opening = Opening::new(def, place, "equip one creature while another dies");
        opening.permanent(P0, names::MOUNTAIN);
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.permanent(P0, props::THIEF.card);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, source, equip_ix)));
        opening.aim(P0, props::GREEN_CREATURE.card);
        // Use a sorcery so it cannot be cast in response to Equip before attachment resolves.
        opening.cast(def, P0, names::STRANGLE);
        opening.aim(P0, props::THIEF.card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Destroy a creature before activating an ability gated by `Tally::CreaturesDied`.
fn tally_activated_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let needs_death = ability.condition().is_some_and(|cond| {
                cond.any(&|c| {
                    matches!(
                        *c,
                        Condition::Compare(
                            Amount::Tally(_, Tally::CreaturesDied, Span::ThisTurn),
                            _,
                            _,
                        )
                    )
                })
            });
            if !needs_death {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(def, place, "destroy a creature then activate");
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, props::FLIER.card);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Put two cards of a searched subtype on top of player 0's library so searching for 1 card
/// finds one and still leaves a second to distinguish count 0 and count 2.
fn subtype_search_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let find_subtype = |ability: &Ability| -> Option<Subtype> {
        let found = std::cell::Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Search { filter, .. } = e {
                    filter.walk(&mut |node| {
                        if let Node::Filter(Filter::SubtypeWord(w)) = node {
                            found.set(Some(w.read(&Words::NONE)));
                        }
                    });
                }
                false
            });
        }
        found.get()
    };
    let partner = |subtype: Subtype| -> Option<&'static str> {
        crate::derive::partner_cards()
            .iter()
            .copied()
            .find(|c| c.name != def.name && c.front().subtypes.read(&Words::NONE).contains(subtype))
            .map(|c| c.name)
    };
    for place in Place::of(def) {
        match place {
            Place::Battlefield(ix) => {
                let source = source_name(def, place);
                for (i, ability) in def.face(ix).abilities.iter().enumerate() {
                    let Some(subtype) = find_subtype(ability) else {
                        continue;
                    };
                    let Some(card) = partner(subtype) else {
                        continue;
                    };
                    let is_dies = ability.trigger().is_some_and(|t| {
                        matches!(t.subject, Subject::This)
                            && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
                    });
                    if is_dies {
                        let mut opening =
                            Opening::new(def, place, "die with matching subtype cards in library");
                        let setup = &mut opening.start.setup.players[P0.index()];
                        setup.library = Vec::leak([&[card, card], setup.library].concat());
                        opening.admit(def, card);
                        opening.cast(def, P0, names::GET_LOST);
                        opening.aim(P0, source);
                        opening.stimuli.push(Stimulus::Keep);
                        out.push(opening);
                    } else if ability.kind() == AbilityKind::Activated
                        && let Ok(index) = u8::try_from(i)
                    {
                        let mut opening = Opening::new(
                            def,
                            place,
                            "activate with matching subtype cards in library",
                        );
                        let setup = &mut opening.start.setup.players[P0.index()];
                        setup.library = Vec::leak([&[card, card], setup.library].concat());
                        opening.admit(def, card);
                        opening.stimuli.extend([
                            Stimulus::Try(Action::activate(P0, source, index)),
                            Stimulus::Keep,
                        ]);
                        out.push(opening);
                    }
                }
            }
            Place::Hand => {
                for ability in def.front().abilities {
                    if !matches!(ability.kind(), AbilityKind::Spell | AbilityKind::Triggered) {
                        continue;
                    }
                    let Some(subtype) = find_subtype(ability) else {
                        continue;
                    };
                    let Some(card) = partner(subtype) else {
                        continue;
                    };
                    let mut opening = Opening::new(
                        def,
                        Place::Hand,
                        "cast with matching subtype cards in library",
                    );
                    let setup = &mut opening.start.setup.players[P0.index()];
                    setup.library = Vec::leak([&[card, card], setup.library].concat());
                    opening.admit(def, card);
                    opening
                        .stimuli
                        .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
                    out.push(opening);
                }
            }
            _ => {}
        }
    }
}

/// An extra 0/0 token dies before the snapshot unless its controller boosts it.
/// A search needs a legal choice even when the standard library has no match.
fn entering_recipient(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    use crate::derive::position::partners;
    let mut opening;
    if has_effect(
        ability,
        &|e| matches!(e, Effect::CreateTokens { token, .. } if token.front().toughness == Some(0)),
    ) {
        opening = Opening::new(def, Place::Hand, "keep an opposing token alive");
        opening.permanent(P1, names::GLORIOUS_ANTHEM);
        opening.admit(def, names::GLORIOUS_ANTHEM);
    } else {
        let filter = find_effect(ability, |e| match e {
            Effect::Search { filter, .. } => Some(*filter),
            _ => None,
        })?;
        let card = crate::derive::partner_cards().iter().copied().find(|c| {
            c.name != def.name
                && partners::matches(filter, P0, &|part| {
                    partners::printed(part, Permanent::new(c.name), c.front(), Zone::Library)
                }) == Some(true)
        })?;
        opening = Opening::new(
            def,
            Place::Hand,
            "search for a matching card as the source enters",
        );
        let mine = &mut opening.start.setup.players[P0.index()];
        mine.library = Vec::leak([&[card.name], mine.library].concat());
        opening.admit(def, card.name);
    }
    opening.cast(def, P0, def.name);
    Some(opening)
}

/// Find an operand even inside a sequence or an optional instruction.
pub(super) fn find_effect<T: Copy>(
    ability: &Ability,
    get: impl Fn(&Effect) -> Option<T>,
) -> Option<T> {
    let found = std::cell::Cell::new(None);
    has_effect(ability, &|e| {
        found.set(get(e));
        found.get().is_some()
    });
    found.get()
}
