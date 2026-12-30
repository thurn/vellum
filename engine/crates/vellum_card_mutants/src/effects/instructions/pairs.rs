//! Neighbouring values of the instructions that name two objects, each changed alone: a fight and
//! an attachment. And those of untapping up to a number of permanents.

use vellum_card::{Amount, Effect, Objects, Players, Stat};

use super::super::super::operands::{amounts, objects_in, objects_of, player_count, recipients};
use super::Kind;

/// The neighbours of an [`Effect::Fight`].
pub(super) fn fight(first: Objects, second: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    objects_of(first, |first| Effect::Fight(first, second), add);
    for (name, second) in objects_in(second, &|second| Effect::Fight(first, second)) {
        let second_name = format!("second: {name}");
        add(
            Kind::EffectObjects,
            second_name,
            Effect::Fight(first, second),
        );
    }
}

/// The neighbours of an [`Effect::MutualDamage`].
pub(super) fn mutual_damage(
    first: Objects,
    second: Objects,
    stat: Stat,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let with = |first, second, stat| Effect::MutualDamage {
        first,
        second,
        stat,
    };
    objects_of(first, |first| with(first, second, stat), add);
    for (name, second) in objects_in(second, &|second| with(first, second, stat)) {
        add(
            Kind::EffectObjects,
            format!("second: {name}"),
            with(first, second, stat),
        );
    }
    let other = if stat == Stat::Power {
        Stat::Toughness
    } else {
        Stat::Power
    };
    add(
        Kind::EffectObjects,
        "other stat".to_owned(),
        with(first, second, other),
    );
}

/// The neighbours of an [`Effect::Attach`] or an [`Effect::ReattachAura`].
pub(super) fn attach(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let (which, to) = match effect {
        Effect::ReattachAura { aura } => {
            return objects_of(aura, |aura| Effect::ReattachAura { aura }, add);
        }
        Effect::Attach { objects, to } => (objects, to),
        Effect::AttachToPlayer { aura, player } => {
            objects_of(aura, |aura| Effect::AttachToPlayer { aura, player }, add);
            for (name, player) in recipients(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::AttachToPlayer { aura, player },
                );
            }
            return;
        }
        Effect::PutOntoAttachedToPlayer { cards, player } => {
            objects_of(
                cards,
                |cards| Effect::PutOntoAttachedToPlayer { cards, player },
                add,
            );
            for (name, player) in recipients(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::PutOntoAttachedToPlayer { cards, player },
                );
            }
            return;
        }
        _ => unreachable!("an instruction that attaches"),
    };
    objects_of(which, |objects| Effect::Attach { objects, to }, add);
    for (name, to) in objects_in(to, &|to| Effect::Attach { objects: which, to }) {
        add(
            Kind::EffectObjects,
            format!("to: {name}"),
            Effect::Attach { objects: which, to },
        );
    }
}

/// The neighbours of an [`Effect::UntapUpTo`].
pub(super) fn untap_up_to(
    player: Players,
    count: Amount,
    permanents: Objects,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let with = |count, permanents| Effect::UntapUpTo {
        player,
        count,
        permanents,
    };
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, with(count, permanents));
    }
    objects_of(permanents, |permanents| with(count, permanents), add);
}

/// The neighbours of an instruction that changes a player's life total by an amount.
pub(super) fn life(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::GainLife { player, amount } => {
            player_count(
                player,
                amount,
                |player, amount| Effect::GainLife { player, amount },
                add,
            );
        }
        Effect::LoseLife { player, amount } => {
            player_count(
                player,
                amount,
                |player, amount| Effect::LoseLife { player, amount },
                add,
            );
        }
        Effect::SetLife { player, to } => {
            player_count(player, to, |player, to| Effect::SetLife { player, to }, add);
        }
        _ => unreachable!("an instruction about life"),
    }
}
