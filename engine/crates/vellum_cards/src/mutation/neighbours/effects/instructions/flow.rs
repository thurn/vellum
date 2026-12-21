//! Neighbouring values of instructions that may be done, or done again.

use vellum_card::{AbilityIx, Amount, Condition, DieResult, Effect, Objects, Players, Stop};

use super::super::super::{here, operands};
use super::super::accepted;
use super::{Kind, amounts, chooser, leak, leak_slice, objects, players};

/// Change what the delayed ability receives without changing which ability runs.
/// When it carries nothing, omit just this scheduling instruction.
pub(super) fn delay(
    ability: AbilityIx,
    carrying: Option<Amount>,
    object: Option<Objects>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let delay = |carrying, object| Effect::Delay {
        ability,
        carrying,
        object,
    };
    for (name, amount) in carrying.map(amounts).unwrap_or_default() {
        add(Kind::Amount, name, delay(Some(amount), object));
    }
    if let Some(which) = object {
        let alternatives = operands::valid_objects(which, &|o| delay(carrying, Some(o)));
        let mut found: Vec<_> = alternatives
            .into_iter()
            .map(|(name, o)| (name, delay(carrying, Some(o))))
            .collect();
        if accepted(delay(carrying, None)) {
            found.push(("carry no objects".to_owned(), delay(carrying, None)));
        }
        for (name, changed) in here("Objects", &which, found) {
            add(Kind::EffectObjects, name, changed);
        }
    } else if carrying.is_none() {
        add(
            Kind::SequenceStep,
            "omit the delay".to_owned(),
            Effect::NOTHING,
        );
    }
}

/// An [`Effect::May`]'s neighbours: the effect done without the choice, and another player to
/// choose.
pub(super) fn may(
    player: Players,
    effect: &'static Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(Kind::May, "without the may".to_owned(), *effect);
    for (name, player) in chooser(player) {
        add(Kind::EffectPlayers, name, Effect::May { player, effect });
    }
}

pub(super) fn negated(condition: &'static Condition) -> &'static Condition {
    match *condition {
        Condition::Not(inner) => inner,
        _ => leak(Condition::Not(condition)),
    }
}

/// An [`Effect::Repeat`]'s neighbours: the body once, as though the process were never
/// repeated; the condition that keeps it going negated; and another player to ask.
pub(super) fn repeat(
    player: Players,
    body: &'static Effect,
    stop: Stop,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(Kind::May, "without the repeat".to_owned(), *body);
    // Negating a repeat-with-action condition can make it hold when an empty library
    // makes both the body and the action impossible.
    if let Stop::Unless(condition) = stop {
        let stop = Stop::Unless(negated(condition));
        add(
            Kind::EffectCondition,
            "condition negated".to_owned(),
            Effect::Repeat { player, body, stop },
        );
    }
    if matches!(stop, Stop::PlayerChooses) {
        for (name, player) in chooser(player) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::Repeat { player, body, stop },
            );
        }
    } else {
        // Non-`PlayerChooses` repeats never read `player` in `vellum_rules::interpret::repeat`.
        operands::unused_player(player);
    }
}

/// An [`Effect::ForEachPlayer`]'s neighbours: the effect done for other players.
pub(super) fn for_each_player(
    who: Players,
    effect: &'static Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, players) in players(who) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::ForEachPlayer { players, effect },
        );
    }
}

/// An [`Effect::ForEachObject`]'s neighbours: the effect done for other objects.
pub(super) fn for_each_object(
    which: Objects,
    effect: &'static Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, objects) in objects(which) {
        add(
            Kind::EffectObjects,
            name,
            Effect::ForEachObject { objects, effect },
        );
    }
}

/// An [`Effect::Reflexive`]'s neighbours: its condition negated, and another number carried.
/// The reflexive ability's own neighbours are that ability's.
pub(super) fn reflexive(
    condition: Option<Condition>,
    ability: AbilityIx,
    carrying: Option<&'static Amount>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if let Some(condition) = condition {
        let negated = match condition {
            Condition::Not(inner) => *inner,
            _ => Condition::Not(leak(condition)),
        };
        let condition = Some(negated);
        add(
            Kind::EffectCondition,
            "condition negated".to_owned(),
            Effect::Reflexive {
                condition,
                ability,
                carrying,
            },
        );
    }
    for (name, amount) in carrying.map(|a| amounts(*a)).unwrap_or_default() {
        let carrying = Some(leak(amount));
        add(
            Kind::Amount,
            name,
            Effect::Reflexive {
                condition,
                ability,
                carrying,
            },
        );
    }
}

/// An [`Effect::RollDie`]'s neighbours: each boundary between two rows of its results table
/// moved one result up or down, where both rows keep a result.
pub(super) fn roll_die(
    player: &'static Players,
    sides: u8,
    results: &'static [DieResult],
    add: &mut impl FnMut(Kind, String, Effect),
) {
    // `Effect::RollDie` rolls one die via `Run::one` and no rule or trigger observes which
    // player rolled it, so no two-player game can distinguish another player here.
    operands::fixed_player(*player);
    for i in 1..results.len() {
        let (below, above) = (results[i - 1], results[i]);
        for (name, boundary) in [("up", above.low + 1), ("down", above.low - 1)] {
            if boundary <= below.low || boundary > above.high {
                continue;
            }
            let mut rows = results.to_vec();
            rows[i - 1].high = boundary - 1;
            rows[i].low = boundary;
            add(
                Kind::EffectCondition,
                format!("row {i} starts one {name}"),
                Effect::RollDie(vellum_card::Roll {
                    player,
                    sides,
                    results: leak_slice(rows),
                }),
            );
        }
    }
}

/// A condition can narrow an otherwise unrestricted target on resolution.
/// Mutate that test independently of which targets can be chosen on cast.
pub(super) fn target_condition(
    spec: vellum_card::SpecIx,
    filter: vellum_card::Filter,
    build: &dyn Fn(Condition) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    use super::super::super::targets;
    let Some(target) = targets::targets().get(spec.index()) else {
        return;
    };
    let which = Objects::Target(spec);
    let change = |f| build(Condition::Is(which, f));
    for (name, other) in
        targets::filters_matching(filter, targets::Scope::Target(target.kind), &|f| {
            accepted(change(f))
        })
    {
        add(Kind::EffectCondition, name, change(other));
    }
    operands::objects_of(which, |o| build(Condition::Is(o, filter)), add);
}
