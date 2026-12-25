//! Openings that show what a target filter refuses, where the usual positions hold an object
//! that the printed filter and a neighbouring one treat alike.

use vellum_card::{Ability, CardDef, Comparison, Filter, Stat, StatValue, TargetKind, Types, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, THEM};

use super::apart::{IN_PLAY, bare};
use super::reach::{attacker, present};
use super::sequences::{add_mana_lands, find_safe_permanent};
use crate::derive::PREFIX;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::{Opening, cast_partner, matches};
use crate::derive::witness::damage::add_permanent;
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    out.extend(mentor_a_weaker_creature(def));
    out.extend(counter_a_spell_with_two_targets(def));
    counter_a_spell_of_one_color(def, out);
}

/// Attack beside a creature with less power that is no artifact. The 0-power creature of the
/// earlier mentor position is an artifact creature, which "target artifact" takes too.
fn mentor_a_weaker_creature(def: &'static CardDef) -> Option<Opening> {
    let face = def.front();
    let power = face.power?;
    if power < 1 || !face.abilities.iter().any(Ability::is_mentor) {
        return None;
    }
    let weaker = Filter::All(Vec::leak(vec![
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
        Filter::stat(Stat::Power, Comparison::LessThan, StatValue::Number(power)),
        Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(0)),
    ]));
    let mut opening = bare(def, IN_PLAY, "mentor a weaker creature that is no artifact");
    let creature = attacker(def, &opening, weaker, P0)?;
    add_permanent(&mut opening, def, P0, creature);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Counter Electrolyze aimed at a creature and a player. "Target spell that targets a creature"
/// takes it, and "that targets only a creature" does not.
fn counter_a_spell_with_two_targets(def: &'static CardDef) -> Option<Opening> {
    let spell = def.front().spell_ability()?;
    let [target] = spell.targets() else {
        return None;
    };
    if def.name == names::ELECTROLYZE
        || target.kind != TargetKind::Spell
        || !matches!(target.filter, Filter::Targets { only: false, .. })
    {
        return None;
    }
    let electrolyze = CARDS.get(names::ELECTROLYZE)?;
    let mut opening = bare(def, Place::Hand, "answer a spell with two kinds of target");
    let creature = props::GREEN_CREATURE.card;
    opening.permanent(P1, creature);
    opening.admit(def, creature);
    add_mana_lands(&mut opening, P0, electrolyze.front().cost);
    add_mana_lands(&mut opening, P0, def.front().cost);
    opening.cast(def, P0, names::ELECTROLYZE);
    opening.aim(P0, creature);
    opening.stimuli.extend([
        Stimulus::Aim(ME.targets_player(THEM)),
        Stimulus::TryRespond(P0, Action::cast(P0, def.name)),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// Counter a spell of only one of the colors the filter names, once for each. A green and white
/// spell is also one that a filter with white in place of green takes.
fn counter_a_spell_of_one_color(def: &'static CardDef, out: &mut Vec<Opening>) {
    let Some([target]) = def.front().spell_ability().map(Ability::targets) else {
        return;
    };
    let Filter::AnyOf(colors) = target.filter else {
        return;
    };
    if target.kind != TargetKind::Spell
        || !(colors.iter()).all(|color| matches!(color, Filter::ColorWords(_)))
    {
        return;
    }
    for (i, &color) in colors.iter().enumerate() {
        let only = Filter::All(Vec::leak(vec![
            color,
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Multicolored),
        ]));
        let Some(lead) = cast_partner(def, P0, only, Zone::Stack) else {
            continue;
        };
        let Some(card) = CARDS.get(lead) else {
            continue;
        };
        let mut opening = bare(
            def,
            Place::Hand,
            format!("counter a spell of color {i} alone"),
        );
        add_mana_lands(&mut opening, P0, card.front().cost);
        add_mana_lands(&mut opening, P0, def.front().cost);
        opening.cast(def, P0, lead);
        opening.stimuli.extend([
            Stimulus::TryRespond(P0, Action::cast(P0, def.name)),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// `filter` with each "multicolored" made "with a color", or `None` when it has none.
fn with_one_color(filter: Filter) -> Option<Filter> {
    let each = |parts: &[Filter]| -> Option<&'static [Filter]> {
        let changed: Vec<_> = parts.iter().map(|&part| with_one_color(part)).collect();
        changed.iter().any(Option::is_some).then(|| {
            let parts = parts.iter().zip(changed);
            &*Vec::leak(parts.map(|(&p, c)| c.unwrap_or(p)).collect())
        })
    };
    match filter {
        Filter::Multicolored | Filter::ColorCount(_) => Some(Filter::Colored),
        Filter::All(parts) => each(parts).map(Filter::All),
        Filter::AnyOf(parts) => each(parts).map(Filter::AnyOf),
        _ => None,
    }
}

/// The positions in which a spell for a multicolored permanent or spell has only those of one
/// color to target, one for each kind of permanent, so it can't be cast.
pub(super) fn unavailable(def: &'static CardDef, next: usize) -> Vec<Scenario> {
    let mut out = Vec::new();
    let Some(spell) = def.front().spell_ability() else {
        return out;
    };
    let [target] = spell.targets() else {
        return out;
    };
    let Some(relaxed) = with_one_color(target.filter) else {
        return out;
    };
    let on_stack = match target.kind {
        TargetKind::Permanent => false,
        TargetKind::Spell => true,
        _ => return out,
    };
    let kinds = std::iter::once(relaxed).chain(partners::exclusive_subjects(relaxed));
    for kind in kinds {
        let mut opening = bare(def, Place::Hand, "");
        let (zone, seat) = if on_stack {
            (Zone::Stack, P0)
        } else {
            (Zone::Battlefield, P1)
        };
        let refused =
            |c: &CardDef| matches(kind, c, seat, zone) && !matches(target.filter, c, seat, zone);
        let Some(card) = find_safe_permanent(def, |c| {
            refused(c) && !c.front().types.contains(Types::LAND) && !present(&opening, c.name)
        }) else {
            continue;
        };
        let mut actions = Vec::new();
        if on_stack {
            if let Some(cost) = CARDS.get(card).map(|c| c.front().cost) {
                add_mana_lands(&mut opening, P0, cost);
            }
            add_mana_lands(&mut opening, P0, def.front().cost);
            opening.hand(P0, card);
            opening.admit(def, card);
            // With no spell to answer with, player 0 would get no priority to ask at.
            opening.hand(P0, props::INSTANT.card);
            actions.push(Action::cast(P0, card));
        } else {
            add_permanent(&mut opening, def, P1, Permanent::new(card));
        }
        actions.push(Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: def.name,
            available: false,
        }));
        let name = String::leak(format!(
            "{PREFIX} {}: unavailable from hand against an object of one color",
            next + out.len(),
        ));
        let scenario = Scenario {
            name,
            actions: Vec::leak(actions),
            ..opening.start
        };
        if vellum_scenario::run(&CARDS, &scenario).is_ok() {
            out.push(scenario);
        }
    }
    out
}
