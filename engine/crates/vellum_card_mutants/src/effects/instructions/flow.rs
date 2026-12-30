//! Neighbouring values of instructions that may be done, or done again.

use vellum_card::{
    AbilityIx, Amount, Condition, Cost, CostAction, CostPart, DieResult, Effect, Objects, Parity,
    Players, Removed, Stop,
};

use super::super::super::costs::unsigned;
use super::super::super::{here, operands};
use super::super::accepted;
use super::{Kind, amounts, chooser, leak, leak_slice, objects, players};

/// Change what the delayed ability receives without changing which ability runs.
/// When it carries nothing, omit just this scheduling instruction.
pub(super) fn delay(
    ability: AbilityIx,
    carrying: Option<Amount>,
    object: Option<Objects>,
    player: Option<Players>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let delay = |carrying, object| Effect::Delay {
        ability,
        carrying,
        object,
        player,
    };
    for (name, amount) in carrying.map_or_default(amounts) {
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

/// An [`Effect::Unless`]'s neighbours: the effect with no way to stop it, and another amount to pay
/// where the cost is an amount or a number of the payer's own counters.
pub(super) fn unless(
    effect: &'static Effect,
    player: Players,
    cost: Cost,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(Kind::Unless, "without the unless".to_owned(), *effect);
    let costs: Vec<(String, CostPart)> = match *cost.parts() {
        // "Pays {1} for each card in your graveyard": another amount.
        [CostPart::GenericFor(amount)] => amounts(*amount)
            .into_iter()
            .map(|(name, amount)| (name, CostPart::GenericFor(leak(amount))))
            .collect(),
        [CostPart::PayCountersFor(kind, amount)] => amounts(*amount)
            .into_iter()
            .map(|(name, amount)| (name, CostPart::PayCountersFor(kind, leak(amount))))
            .collect(),
        [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::For(amount)))] => {
            amounts(*amount)
                .into_iter()
                .map(|(name, amount)| {
                    let removed = Removed::For(leak(amount));
                    (
                        name,
                        CostPart::This(CostAction::RemoveCounters(Some(kind), removed)),
                    )
                })
                .collect()
        }
        [CostPart::PayCounters(kind, n)] => unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| (n.to_string(), CostPart::PayCounters(kind, n)))
            .collect(),
        _ => Vec::new(),
    };
    for (name, part) in costs {
        let cost = Cost::part(leak(part));
        add(
            Kind::Amount,
            name,
            Effect::Unless {
                effect,
                player,
                cost,
            },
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

/// An [`Effect::Repeat`]'s neighbours: the body once, as though the process were never
/// repeated; the condition that keeps it going mutated; and another player to ask.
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
        let build = |c: Condition| Effect::Repeat {
            player,
            body,
            stop: Stop::Unless(leak(c)),
        };
        for (name, changed) in operands::conditions_matching(*condition, &|c| accepted(build(c))) {
            add(Kind::EffectCondition, name, build(changed));
        }
    }
    if let Stop::Times(times) = stop {
        for (name, changed) in operands::amounts(*times) {
            add(
                Kind::Amount,
                name,
                Effect::Repeat {
                    player,
                    body,
                    stop: Stop::Times(leak(changed)),
                },
            );
        }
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

/// An [`Effect::ForEachPlayer`]'s neighbours: the effect done for other players, and "starting
/// with you" left out.
pub(super) fn for_each_player(each: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ForEachPlayer {
        players: who,
        starting_with_you,
        effect,
    } = each
    else {
        return;
    };
    for (name, players) in players(who) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::ForEachPlayer {
                players,
                starting_with_you,
                effect,
            },
        );
    }
    if starting_with_you {
        add(
            Kind::EffectPlayers,
            "starting with the active player".to_owned(),
            Effect::ForEachPlayer {
                players: who,
                starting_with_you: false,
                effect,
            },
        );
    }
}

/// An [`Effect::LoseLifeUnlessEach`]'s neighbours: other players, another number of times,
/// and a greater loss of life for each.
pub(super) fn lose_life_unless_each(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::LoseLifeUnlessEach {
        players: who,
        times,
        life,
        cost,
    } = effect
    else {
        return;
    };
    let build = |players, times, life| Effect::LoseLifeUnlessEach {
        players,
        times,
        life,
        cost,
    };
    for (name, to) in players(who) {
        add(Kind::EffectPlayers, name, build(to, times, life));
    }
    for (name, amount) in amounts(*times) {
        add(Kind::Amount, name, build(who, leak(amount), life));
    }
    add(
        Kind::Amount,
        "life plus one".to_owned(),
        build(who, times, life.saturating_add(1)),
    );
}

/// An [`Effect::EachMayPay`]'s neighbours: the offer made to other players, only one of the things
/// they may give accepted, and what follows happening whatever they gave.
pub(super) fn each_may_pay(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::EachMayPay {
        players: who,
        cost,
        then_unpaid,
    } = effect
    else {
        return;
    };
    for (name, to) in players(who) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::EachMayPay {
                players: to,
                cost,
                then_unpaid,
            },
        );
    }
    if let [vellum_card::CostPart::OneOf(alternatives)] = cost.parts() {
        for (index, &only) in alternatives.iter().enumerate() {
            add(
                Kind::Unless,
                format!("only alternative {index}"),
                Effect::EachMayPay {
                    players: who,
                    cost: only,
                    then_unpaid,
                },
            );
        }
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

/// An [`Effect::Reflexive`]'s neighbours: its condition mutated, and another number carried.
/// The reflexive ability's own neighbours are that ability's.
pub(super) fn reflexive(
    condition: Option<Condition>,
    ability: AbilityIx,
    carrying: Option<&'static Amount>,
    object: Option<&'static Objects>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if object.is_some() {
        add(
            Kind::EffectObjects,
            "carrying nothing".to_owned(),
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                object: None,
            },
        );
    }
    if let Some(condition) = condition {
        let build = |c: Condition| Effect::Reflexive {
            condition: Some(c),
            ability,
            carrying,
            object,
        };
        for (name, changed) in operands::conditions_matching(condition, &|c| accepted(build(c))) {
            add(Kind::EffectCondition, name, build(changed));
        }
    }
    let Some(amount) = carrying else { return };
    let build = |n| Effect::Reflexive {
        condition,
        ability,
        carrying: Some(leak(n)),
        object,
    };
    // A larger "up to that many" still permits every original choice of targets.
    // Carry half the count instead, so choosing the original maximum distinguishes it.
    let changes = if *amount == Amount::ThatMany {
        let half = Amount::Half {
            of: amount,
            round_up: false,
        };
        let found = accepted(build(half)).then(|| ("half that many".to_owned(), half));
        here("Amount", amount, found.into_iter().collect())
    } else {
        operands::amounts_matching(*amount, &|n| accepted(build(n)))
    };
    for (name, changed) in changes {
        add(Kind::Amount, name, build(changed));
    }
}

/// An [`Effect::RollDie`]'s neighbours: each boundary between two rows of its results table
/// moved one result up or down, where both rows keep a result. A roll of several dice has no
/// boundary: its neighbours roll another number of dice or count other results.
pub(super) fn roll_die(roll: vellum_card::Roll, add: &mut impl FnMut(Kind, String, Effect)) {
    let vellum_card::Roll {
        player, results, ..
    } = roll;
    // `Effect::RollDie` rolls one die via `Run::one` and no rule or trigger observes which
    // player rolled it, so no two-player game can distinguish another player here.
    operands::fixed_player(*player);
    if let Some(dice) = roll.dice {
        return roll_dice(roll, *dice, add);
    }
    for (name, results) in moved_rows(results) {
        let changed = Effect::RollDie(vellum_card::Roll { results, ..roll });
        add(Kind::EffectCondition, name, changed);
    }
}

/// A results table with each boundary between two rows moved one result up or down, where both rows
/// keep a result.
pub(super) fn moved_rows(results: &[DieResult]) -> Vec<(String, &'static [DieResult])> {
    let mut moved = Vec::new();
    for i in 1..results.len() {
        let (below, above) = (results[i - 1], results[i]);
        for (name, boundary) in [("up", above.low + 1), ("down", above.low - 1)] {
            if boundary <= below.low || boundary > above.high {
                continue;
            }
            let mut rows = results.to_vec();
            rows[i - 1].high = boundary - 1;
            rows[i].low = boundary;
            moved.push((format!("row {i} starts one {name}"), leak_slice(rows)));
        }
    }
    moved
}

/// [`roll_die`] of several dice together.
fn roll_dice(roll: vellum_card::Roll, dice: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    let rolling = |n: Amount| {
        Effect::RollDie(vellum_card::Roll {
            dice: Some(Box::leak(Box::new(n))),
            ..roll
        })
    };
    for (name, changed) in operands::amounts_matching(dice, &|n| accepted(rolling(n))) {
        add(Kind::Amount, name, rolling(changed));
    }
    for (i, row) in roll.results.iter().enumerate() {
        let mut changed = Vec::new();
        if let Some(parity) = row.each {
            let other = match parity {
                Parity::Odd => Parity::Even,
                Parity::Even | Parity::Any => Parity::Odd,
            };
            let row = DieResult {
                each: Some(other),
                ..*row
            };
            changed.push((format!("row {i} counts {other:?} results"), row));
        }
        if let Some(times) = row.times {
            for n in [times - 1, times + 1].into_iter().filter(|&n| n > 0) {
                let row = DieResult {
                    times: Some(n),
                    ..*row
                };
                changed.push((format!("row {i} for {n} results"), row));
            }
        }
        for (name, row) in changed {
            let mut rows = roll.results.to_vec();
            rows[i] = row;
            let rolled = Effect::RollDie(vellum_card::Roll {
                results: leak_slice(rows),
                ..roll
            });
            add(Kind::EffectCondition, name, rolled);
        }
    }
}
