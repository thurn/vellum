//! Neighbours of instructions to exile or sacrifice objects.

use vellum_card::KeepEffect;
use vellum_card::{Amount, Effect, Objects};

use super::super::super::Kind;
use super::super::super::operands::{amounts_matching, chooser, player_count, players};
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;

/// A fixed reference such as "this creature" may have no legal replacement.
/// In that case, omit the removal itself. The object still has no neighbour.
pub(super) fn removal(
    which: Objects,
    build: fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let found = super::objects_in(which, &build);
    if found.is_empty() {
        add(
            Kind::SequenceStep,
            "omit the removal".to_owned(),
            Effect::NOTHING,
        );
    }
    for (name, other) in found {
        add(Kind::EffectObjects, name, build(other));
    }
}

pub(super) fn neighbours(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::SacrificeChosen {
        player,
        filter,
        count,
        distinct_types,
        other,
    } = effect
    {
        let build = |player, count| Effect::SacrificeChosen {
            player,
            filter,
            count,
            distinct_types,
            other,
        };
        if distinct_types.is_empty() {
            player_count(player, count, build, add);
        } else {
            // `choose_by_type` picks at most one permanent per distinct type, so a fixed count
            // above the number of listed types is equivalent to the card.
            let max_types = distinct_types.0.count_ones();
            for (name, player) in players(player) {
                add(Kind::EffectPlayers, name, build(player, count));
            }
            for (name, count) in amounts_matching(
                count,
                &|a| !matches!(a, Amount::Fixed(n) if u32::from(n) > max_types),
            ) {
                add(Kind::Amount, name, build(player, count));
            }
        }
        let with_filter = |filter| Effect::SacrificeChosen {
            player,
            filter,
            count,
            distinct_types,
            other,
        };
        for (name, changed) in
            filters_matching(filter, Scope::Battlefield, &|f| accepted(with_filter(f)))
        {
            add(Kind::EffectObjects, name, with_filter(changed));
        }
    }
    if let Effect::Keep(KeepEffect::ByPower {
        players,
        among,
        limit,
    }) = effect
    {
        for (name, players) in chooser(players) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::Keep(KeepEffect::ByPower {
                    players,
                    among,
                    limit,
                }),
            );
        }
    }
    keep_up_to(effect, add);
    keep_exactly(effect, add);
    keep_by_type(effect, add);
}

/// The chooser of a keep of one per card type changed.
fn keep_by_type(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::Keep(KeepEffect::ByType {
        players,
        among,
        types,
        chosen_by_you,
    }) = effect
    {
        for (name, players) in chooser(players) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::Keep(KeepEffect::ByType {
                    players,
                    among,
                    types,
                    chosen_by_you,
                }),
            );
        }
    }
    if let Effect::Keep(KeepEffect::DestroyRestByType {
        players,
        among,
        types,
        chosen_by_you,
    }) = effect
    {
        for (name, players) in chooser(players) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::Keep(KeepEffect::DestroyRestByType {
                    players,
                    among,
                    types,
                    chosen_by_you,
                }),
            );
        }
    }
}

/// The chooser of a keep of up to a number changed, and the number by one.
fn keep_up_to(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::Keep(KeepEffect::UpTo {
        player,
        filter,
        count,
    }) = effect
    {
        for (name, player) in chooser(player) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::Keep(KeepEffect::UpTo {
                    player,
                    filter,
                    count,
                }),
            );
        }
        for (name, count) in [
            ("keeps one fewer", count - 1),
            ("keeps one more", count + 1),
        ] {
            add(
                Kind::Amount,
                name.to_owned(),
                Effect::Keep(KeepEffect::UpTo {
                    player,
                    filter,
                    count,
                }),
            );
        }
    }
}

/// The choosers of a keep of a number changed, and the number by one.
fn keep_exactly(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::Keep(KeepEffect::Exactly {
        players,
        among,
        count,
    }) = effect
    {
        let with = |players, count| {
            Effect::Keep(KeepEffect::Exactly {
                players,
                among,
                count,
            })
        };
        for (name, players) in chooser(players) {
            add(Kind::EffectPlayers, name, with(players, count));
        }
        if let Some(less) = count.checked_sub(1) {
            add(
                Kind::Amount,
                "keeps one fewer".to_owned(),
                with(players, less),
            );
        }
        if let Some(more) = count.checked_add(1) {
            add(
                Kind::Amount,
                "keeps one more".to_owned(),
                with(players, more),
            );
        }
    }
}
